// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! JSON, and JSONL (a JSON on each line), read into where each value is in the text. The tree of the values
//! (`json_pane.rs`) shows and copies them as they are written there, so that a number keeps all its digits.

use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;

use gasho_gpui::file_text::normalize_newlines;
use gasho_gpui::palette::fold;
use serde::{Deserialize, Serialize};

use super::formats::{Contents, MAX_TEXT, has_nul_at_start};

#[cfg(test)]
mod tests;

/// The most values of a file that is drawn. A text of [`MAX_TEXT`] has fewer: each takes 2 bytes at least.
const MAX_VALUES: usize = 600_000;
/// The rows that are open at first, at most, unless the outermost values are more.
const FIRST_ROWS: usize = 100;
/// The most characters of a name or a value that are drawn: more than a row has room for.
const DRAWN_CHARACTERS: usize = 600;
/// The most characters of either that its tooltip says.
const TOLD_CHARACTERS: usize = 1000;
/// How many characters before what is found are seen with it at most, where the start of the text is not.
const BEFORE_FOUND: usize = 8;
/// How wide the `…` in place of what is cut is at most ([`width`]).
const CUT: f32 = 1.;
/// What is searched for is looked for in so many characters at once.
const LOOKED_IN: usize = 4096;
/// What is looked through away from the window, in bytes.
const LONG: usize = 100_000;

/// A text that is JSON or JSONL, with where its values are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Document {
    /// The file's, without its BOM.
    text: String,
    /// In the order they start in the text: each is right before those it holds.
    values: Vec<Value>,
    /// The lines of JSONL that are no JSON, by their places among the values.
    broken: Vec<u32>,
    /// Whether it is JSONL, each of whose lines is a value that no other holds.
    lines: bool,
}

impl Document {
    pub(super) fn text(&self) -> &str {
        &self.text
    }
}

/// A value, by where it is in the text, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "(u32, u32, u32, u32)", into = "(u32, u32, u32, u32)")]
struct Value {
    /// The place among the values of the object or the list that holds it: its own place, when none does.
    parent: u32,
    /// Where its name starts, or 0 when it has none: a name is never the first of a text.
    name: u32,
    start: u32,
    end: u32,
}

// As a list of four numbers, a value takes a third of what it would with their names: a file has many.
impl From<(u32, u32, u32, u32)> for Value {
    fn from((parent, name, start, end): (u32, u32, u32, u32)) -> Self {
        Self {
            parent,
            name,
            start,
            end,
        }
    }
}

impl From<Value> for (u32, u32, u32, u32) {
    fn from(value: Value) -> Self {
        (value.parent, value.name, value.start, value.end)
    }
}

pub(super) fn read(bytes: Vec<u8>) -> Contents {
    contents(bytes, false)
}

pub(super) fn read_lines(bytes: Vec<u8>) -> Contents {
    contents(bytes, true)
}

fn contents(bytes: Vec<u8>, lines: bool) -> Contents {
    if has_nul_at_start(&bytes) {
        return Contents::Unknown;
    }
    let Some(text) = decoded(bytes, lines) else {
        return Contents::Unknown;
    };
    // The lines are those of the text shown, which a CR alone ends too.
    let text = normalize_newlines(text.strip_prefix('\u{feff}').unwrap_or(&text)).into_owned();
    if text.trim().is_empty() && text.len() <= MAX_TEXT {
        return Contents::Text(text);
    }
    let read = if lines {
        read_each_line(&text)
    } else {
        read_whole(&text)
    };
    match read {
        Ok((values, broken)) => Contents::Json(Document {
            text,
            values,
            broken,
            lines,
        }),
        Err(Halt::Broken(at)) => {
            let why = format!("JSON の文法が間違っています（{} 行目）。", line_at(&text, at));
            if text.len() <= MAX_TEXT {
                Contents::OnlyText {
                    text,
                    why: format!("{why}テキストで表示しています。"),
                }
            } else {
                Contents::Refused(format!("{why}テキストで表示できるのは、1MB までです。"))
            }
        }
        Err(Halt::TooMany) => Contents::Refused("項目が 60 万個を超えるので、中身は表示しません。".into()),
    }
}

/// The text `bytes` are, if they are one. The last character of a JSONL (`lines`) may be there in part, as a log is
/// written in pieces of so many bytes: it is left out.
fn decoded(mut bytes: Vec<u8>, lines: bool) -> Option<String> {
    let cut = (std::str::from_utf8(&bytes).err()).filter(|error| lines && error.error_len().is_none());
    if let Some(cut) = cut {
        bytes.truncate(cut.valid_up_to());
    }
    String::from_utf8(bytes).ok()
}

/// What JSON has for blank between its values.
const BLANK: [char; 4] = [' ', '\t', '\n', '\r'];

/// The line, from 1, that `at` is on. The end of the text is on the last line with something on it.
fn line_at(text: &str, at: usize) -> usize {
    let at = at.min(text.trim_end_matches(BLANK).len());
    1 + text.as_bytes()[..at].iter().filter(|&&byte| byte == b'\n').count()
}

/// The values of a text, and those of them that are lines which are no JSON.
type Read = (Vec<Value>, Vec<u32>);

fn read_whole(text: &str) -> Result<Read, Halt> {
    let mut reader = Reader {
        text: text.as_bytes(),
        at: 0,
        values: Vec::new(),
    };
    reader.value()?;
    Ok((reader.values, Vec::new()))
}

/// A line that is no JSON, as the last of a log being written is, leaves the others to be read.
fn read_each_line(text: &str) -> Result<Read, Halt> {
    let mut reader = Reader {
        text: &[],
        at: 0,
        values: Vec::new(),
    };
    let mut broken = Vec::new();
    let mut first_broken = 0;
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let end = start + line.len();
        let written = line.trim();
        if !written.is_empty() {
            let place = reader.values.len();
            (reader.text, reader.at) = (&text.as_bytes()[..end], start);
            match reader.value() {
                Ok(()) => {}
                Err(Halt::TooMany) => return Err(Halt::TooMany),
                Err(Halt::Broken(_)) => {
                    let start = end - line.trim_start().len();
                    if broken.is_empty() {
                        first_broken = start;
                    }
                    broken.push(place as u32);
                    reader.values.truncate(place);
                    reader.values.push(Value {
                        parent: place as u32,
                        name: 0,
                        start: start as u32,
                        end: (start + written.len()) as u32,
                    });
                }
            }
        }
        start = end;
    }
    // Not one line is JSON.
    if broken.len() == reader.values.len() {
        return Err(Halt::Broken(first_broken));
    }
    Ok((reader.values, broken))
}

/// Why a text is not read to its end.
#[derive(Debug, PartialEq, Eq)]
enum Halt {
    /// It breaks the grammar there (RFC 8259).
    Broken(usize),
    /// It has more than [`MAX_VALUES`].
    TooMany,
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
    values: Vec<Value>,
}

impl Reader<'_> {
    /// Reads the one value of what is left of the text, with those it holds. It does not call itself for these: a text
    /// may nest them deeper than the stack goes.
    fn value(&mut self) -> Result<(), Halt> {
        // The objects and the lists it is in, the innermost last.
        let mut open: Vec<usize> = Vec::new();
        let mut name = 0;
        self.skip_blank();
        loop {
            let place = self.values.len();
            if place >= MAX_VALUES {
                return Err(Halt::TooMany);
            }
            let start = self.at;
            let closing = match self.peek() {
                Some(b'{') => Some(b'}'),
                Some(b'[') => Some(b']'),
                _ => None,
            };
            if closing.is_some() {
                self.at += 1;
            } else {
                self.scalar()?;
            }
            self.values.push(Value {
                parent: open.last().copied().unwrap_or(place) as u32,
                name,
                start: start as u32,
                end: self.at as u32,
            });
            if closing.is_some() {
                self.skip_blank();
                if self.peek() == closing {
                    self.close(place);
                } else {
                    open.push(place);
                    name = self.name_in(place)?;
                    continue;
                }
            }
            // After a value: the next one of what holds it, or the end of that, after which comes the same.
            loop {
                self.skip_blank();
                let Some(&holder) = open.last() else {
                    return if self.at == self.text.len() {
                        Ok(())
                    } else {
                        self.broken()
                    };
                };
                match (self.peek(), self.opening(holder)) {
                    (Some(b','), _) => {
                        self.at += 1;
                        name = self.name_in(holder)?;
                        break;
                    }
                    (Some(b'}'), b'{') | (Some(b']'), b'[') => {
                        self.close(holder);
                        open.pop();
                    }
                    _ => return self.broken(),
                }
            }
        }
    }

    fn broken<T>(&self) -> Result<T, Halt> {
        Err(Halt::Broken(self.at))
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn skip_blank(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn take(&mut self, byte: u8) -> Result<(), Halt> {
        if self.peek() != Some(byte) {
            return self.broken();
        }
        self.at += 1;
        Ok(())
    }

    /// What the value at `place` starts with.
    fn opening(&self, place: usize) -> u8 {
        self.text[self.values[place].start as usize]
    }

    /// Ends the object or the list at `place` with the bracket it is at.
    fn close(&mut self, place: usize) {
        self.at += 1;
        self.values[place].end = self.at as u32;
    }

    /// Goes to the next value of the object or the list at `holder`, past its name: where that starts, or 0 in a list.
    fn name_in(&mut self, holder: usize) -> Result<u32, Halt> {
        self.skip_blank();
        if self.opening(holder) == b'[' {
            return Ok(0);
        }
        let name = self.at;
        self.string()?;
        self.skip_blank();
        self.take(b':')?;
        self.skip_blank();
        Ok(name as u32)
    }

    fn scalar(&mut self) -> Result<(), Halt> {
        match self.peek() {
            Some(b'"') => self.string(),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b't') => self.word("true"),
            Some(b'f') => self.word("false"),
            Some(b'n') => self.word("null"),
            _ => self.broken(),
        }
    }

    fn word(&mut self, word: &str) -> Result<(), Halt> {
        word.bytes().try_for_each(|byte| self.take(byte))
    }

    fn string(&mut self) -> Result<(), Halt> {
        self.take(b'"')?;
        loop {
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(());
                }
                Some(b'\\') => {
                    self.at += 1;
                    self.escape()?;
                }
                // A line break, as any control character, is only there escaped.
                None | Some(..=0x1f) => return self.broken(),
                Some(_) => self.at += 1,
            }
        }
    }

    fn escape(&mut self) -> Result<(), Halt> {
        match self.peek() {
            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => self.at += 1,
            Some(b'u') => {
                self.at += 1;
                for _ in 0..4 {
                    if !self.peek().is_some_and(|byte| byte.is_ascii_hexdigit()) {
                        return self.broken();
                    }
                    self.at += 1;
                }
            }
            _ => return self.broken(),
        }
        Ok(())
    }

    fn number(&mut self) -> Result<(), Halt> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        // No other digit follows a 0.
        if self.peek() == Some(b'0') {
            self.at += 1;
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        Ok(())
    }

    /// One digit at least.
    fn digits(&mut self) -> Result<(), Halt> {
        let first = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
        if self.at == first { self.broken() } else { Ok(()) }
    }
}

/// The values of a [`Document`], each with what holds it and what it holds. A value is known by its place among them.
pub(super) struct Tree {
    text: String,
    nodes: Vec<Node>,
    lines: bool,
}

struct Node {
    parent: Option<u32>,
    /// Where its name starts, or 0 when it has none.
    name: u32,
    start: u32,
    end: u32,
    /// The place of the first value after those it holds, and those they hold.
    after: u32,
    /// How many hold it, one in another.
    depth: u32,
    /// Which it is, from 0, of what holds it. Of a line of JSONL: which line it is, from 1.
    number: u32,
    /// How many it holds, without those they hold.
    count: u32,
    /// A line of JSONL that is no JSON.
    broken: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Object,
    List,
    Text,
    Number,
    /// `true`, `false` or `null`.
    Word,
    /// A line of JSONL that is no JSON.
    Broken,
}

impl Tree {
    pub(super) fn new(document: Document) -> Self {
        let Document {
            text,
            values,
            broken,
            lines,
        } = document;
        let mut nodes: Vec<Node> = Vec::with_capacity(values.len());
        // The line that starts at or before `counted`.
        let (mut line, mut counted) = (1, 0);
        for (place, value) in values.into_iter().enumerate() {
            let parent = Some(value.parent).filter(|&parent| (parent as usize) < place);
            let (depth, number) = if let Some(parent) = parent {
                let holder = &mut nodes[parent as usize];
                holder.count += 1;
                (holder.depth + 1, holder.count - 1)
            } else {
                let start = value.start as usize;
                let between = text.get(counted..start).unwrap_or_default();
                line += between.bytes().filter(|&byte| byte == b'\n').count() as u32;
                counted = start;
                (0, line)
            };
            nodes.push(Node {
                parent,
                name: value.name,
                start: value.start,
                end: value.end,
                after: place as u32 + 1,
                depth,
                number,
                count: 0,
                broken: false,
            });
        }
        for place in (0..nodes.len()).rev() {
            let after = nodes[place].after;
            if let Some(parent) = nodes[place].parent {
                let holder = &mut nodes[parent as usize];
                holder.after = holder.after.max(after);
            }
        }
        for place in broken {
            if let Some(node) = nodes.get_mut(place as usize) {
                node.broken = true;
            }
        }
        Self { text, nodes, lines }
    }

    /// The first value that has a row. What holds all of a JSON has none: its values are the outermost rows.
    pub(super) fn first(&self) -> usize {
        usize::from(!self.lines && !self.nodes.is_empty() && self.holds(0))
    }

    /// Whether each value is open at first: level by level, as long as they take no more than [`FIRST_ROWS`]. Of JSONL,
    /// none is, for each to be a row.
    pub(super) fn open_at_first(&self) -> Vec<bool> {
        if self.lines {
            return vec![false; self.nodes.len()];
        }
        let deepest = self.nodes.iter().map(|node| node.depth).max().unwrap_or_default();
        let mut levels = vec![0; deepest as usize + 1];
        for node in &self.nodes {
            levels[node.depth as usize] += 1;
        }
        let outermost = self.first();
        let (mut shown, mut rows) = (outermost, 0);
        for (depth, count) in levels.into_iter().enumerate().skip(outermost) {
            rows += count;
            if rows > FIRST_ROWS && depth > outermost {
                break;
            }
            shown = depth;
        }
        self.nodes.iter().map(|node| (node.depth as usize) < shown).collect()
    }

    /// The values that have a row, in order, while those that `open` tells are open.
    pub(super) fn rows(&self, open: &[bool]) -> Vec<usize> {
        let mut rows = Vec::new();
        let mut place = self.first();
        while let Some(node) = self.nodes.get(place) {
            rows.push(place);
            place = if open.get(place) == Some(&true) {
                place + 1
            } else {
                node.after as usize
            };
        }
        rows
    }

    /// How many values hold it, of those that have a row.
    pub(super) fn indent(&self, place: usize) -> usize {
        (self.nodes[place].depth as usize).saturating_sub(self.first())
    }

    pub(super) fn holds(&self, place: usize) -> bool {
        self.nodes[place].count > 0
    }

    /// The values that hold it, the innermost first.
    pub(super) fn holders(&self, place: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(self.parent(place), move |&place| self.parent(place))
    }

    pub(super) fn kind(&self, place: usize) -> Kind {
        if self.nodes[place].broken {
            return Kind::Broken;
        }
        match self.written(place).as_bytes().first() {
            Some(b'{') => Kind::Object,
            Some(b'[') => Kind::List,
            Some(b'"') => Kind::Text,
            Some(b't' | b'f' | b'n') => Kind::Word,
            _ => Kind::Number,
        }
    }

    /// The value as it is written in the file.
    fn written(&self, place: usize) -> &str {
        let node = &self.nodes[place];
        self.text
            .get(node.start as usize..node.end as usize)
            .unwrap_or_default()
    }

    /// Its name in the object that holds it, as it is written between its quotes.
    fn written_name(&self, place: usize) -> Option<&str> {
        let name = self.nodes[place].name as usize;
        let rest = self.text.get(name + 1..).filter(|_| name > 0)?;
        let mut escaped = false;
        let end = rest.bytes().position(|byte| {
            let ends = byte == b'"' && !escaped;
            escaped = byte == b'\\' && !escaped;
            ends
        });
        Some(&rest[..end.unwrap_or(rest.len())])
    }

    /// Its name in the object that holds it.
    fn name(&self, place: usize) -> Option<impl Iterator<Item = char>> {
        self.written_name(place).map(|name| characters(name, true))
    }

    /// What the value says: the characters of a string, and any other as it is written.
    fn said(&self, place: usize) -> impl Iterator<Item = char> {
        let written = self.written(place);
        let string = (written.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')))
            .filter(|_| self.kind(place) == Kind::Text);
        characters(string.unwrap_or(written), string.is_some())
    }

    /// Its name, as a row shows it: an empty one as it is written, to be seen.
    pub(super) fn drawn_name(&self, place: usize) -> Option<String> {
        self.name_of(place, DRAWN_CHARACTERS)
    }

    /// Its name, as the tooltip of its row says it.
    pub(super) fn told_name(&self, place: usize) -> Option<String> {
        self.name_of(place, TOLD_CHARACTERS)
    }

    fn name_of(&self, place: usize, most: usize) -> Option<String> {
        let name = drawn(self.name(place)?, true, most);
        Some(if name.is_empty() { "\"\"".into() } else { name })
    }

    /// What tells it from the others that have no name: its number in the list that holds it, or that of its line.
    pub(super) fn number(&self, place: usize) -> Option<u32> {
        let node = &self.nodes[place];
        (node.name == 0 && (node.parent.is_some() || self.lines)).then_some(node.number)
    }

    /// The value on one line, as a row shows it.
    pub(super) fn drawn_value(&self, place: usize) -> String {
        self.value_of(place, DRAWN_CHARACTERS)
    }

    /// The value, as the tooltip of its row says it.
    pub(super) fn told_value(&self, place: usize) -> String {
        self.value_of(place, TOLD_CHARACTERS)
    }

    fn value_of(&self, place: usize, most: usize) -> String {
        let text = self.kind(place) == Kind::Text;
        let said = drawn(self.on_one_line(place), text, most);
        if text { format!("\"{said}\"") } else { said }
    }

    /// What it says, the blank between the parts of what holds others as one space. A line that is no JSON is as it is.
    fn on_one_line(&self, place: usize) -> impl Iterator<Item = char> {
        let as_it_is = matches!(self.kind(place), Kind::Text | Kind::Broken);
        let (mut in_string, mut escaped, mut blank) = (as_it_is, false, false);
        self.said(place).filter_map(move |c| {
            if !as_it_is {
                let ends = c == '"' && !escaped;
                escaped = in_string && c == '\\' && !escaped;
                in_string ^= ends;
            }
            let after_blank = std::mem::replace(&mut blank, !in_string && c.is_whitespace());
            match (after_blank, blank) {
                (true, true) => None,
                (false, true) => Some(' '),
                _ => Some(c),
            }
        })
    }

    /// Where what [`Tree::find`] found the value by is in its name, or else in what it says.
    pub(super) fn locate(&self, place: usize, query: &str) -> Option<Found> {
        let query = fold(query);
        let in_name = (self.name(place)).and_then(|name| Found::look(name.collect(), &query, true));
        if in_name.is_some() || self.holds(place) {
            return in_name;
        }
        let text = self.kind(place) == Kind::Text;
        let found = Found::look(self.on_one_line(place).collect(), &query, text)?;
        Some(Found {
            in_name: false,
            in_quotes: text,
            ..found
        })
    }

    /// Whether it says so much that [`Tree::locate`] may take longer than a frame.
    pub(super) fn is_long(&self, place: usize) -> bool {
        !self.holds(place) && self.written(place).len() > LONG
    }

    /// How many values it holds: `[2]`, `{3}`.
    pub(super) fn drawn_count(&self, place: usize) -> Option<String> {
        let count = self.nodes[place].count;
        (count > 0).then(|| match self.kind(place) {
            Kind::List => format!("[{count}]"),
            _ => format!("{{{count}}}"),
        })
    }

    /// The way to it from the outermost value, or from that of its line: `items[3].name`. Empty for that value itself.
    pub(super) fn path(&self, place: usize) -> String {
        let mut steps: Vec<usize> = std::iter::once(place).chain(self.holders(place)).collect();
        steps.pop();
        let mut path = String::new();
        for &step in steps.iter().rev() {
            match self.name(step).map(|name| name.collect::<String>()) {
                None => {
                    let _ = write!(path, "[{}]", self.nodes[step].number);
                }
                Some(name) if is_identifier(&name) => {
                    if !path.is_empty() {
                        path.push('.');
                    }
                    path.push_str(&name);
                }
                Some(name) => {
                    let _ = write!(path, "[{}]", serde_json::Value::from(name));
                }
            }
        }
        path
    }

    /// The value to be copied.
    pub(super) fn copied(&self, place: usize) -> String {
        self.said(place).collect()
    }

    /// The values that have `query` in their name, or, holding none, in what they say, as the app's other searches find
    /// it (`palette.rs`).
    pub(super) fn find(&self, query: &str) -> Vec<usize> {
        let query = fold(query);
        if query.is_empty() {
            return Vec::new();
        }
        // A row shows a line break as JSON writes it, and so it may be typed.
        let as_drawn = query.contains('\\');
        let mut text = String::new();
        let mut has_query = |characters: &mut dyn Iterator<Item = char>, quoted: bool| {
            text.clear();
            text.extend(characters);
            fold(&text).contains(&query) || as_drawn && fold(&drawn(text.chars(), quoted, usize::MAX)).contains(&query)
        };
        (0..self.nodes.len())
            .filter(|&place| {
                self.name(place).is_some_and(|mut name| has_query(&mut name, true))
                    || !self.holds(place) && has_query(&mut self.said(place), self.kind(place) == Kind::Text)
            })
            .collect()
    }

    /// Where the values that hold others, and those at `also`, are in `now`, the same file read again: those of the same
    /// names and numbers all the way to them.
    pub(super) fn places_in(&self, now: &Tree, also: &[usize]) -> HashMap<usize, usize> {
        let steps: Vec<_> = also.iter().map(|&place| self.step(place)).collect();
        // Of the values an object has by the same name, the first is the first, and so on.
        let mut times = HashMap::new();
        let mut places_now = HashMap::new();
        for place in 0..now.nodes.len() {
            let step = now.step(place);
            if now.holds(place) || steps.contains(&step) {
                let time = times.entry((now.parent(place), step)).or_insert(0_usize);
                places_now.insert((now.parent(place), step, *time), place);
                *time += 1;
            }
        }
        let mut times = HashMap::new();
        let mut places: HashMap<usize, usize> = HashMap::new();
        for place in 0..self.nodes.len() {
            let step = self.step(place);
            if !self.holds(place) && !steps.contains(&step) {
                continue;
            }
            let parent = match self.parent(place) {
                Some(parent) => match places.get(&parent) {
                    Some(&parent) => Some(parent),
                    None => continue,
                },
                None => None,
            };
            let time = times.entry((parent, step)).or_insert(0_usize);
            if let Some(&now) = places_now.get(&(parent, step, *time)) {
                places.insert(place, now);
            }
            *time += 1;
        }
        places
    }

    fn parent(&self, place: usize) -> Option<usize> {
        self.nodes[place].parent.map(|parent| parent as usize)
    }

    /// What tells it from the others in what holds it: its name, or else its number.
    fn step(&self, place: usize) -> Result<&str, u32> {
        let node = &self.nodes[place];
        match self.written_name(place) {
            Some(name) => Ok(name),
            // What holds all of a JSON is the one there is, whatever line it starts on.
            None if node.parent.is_none() && !self.lines => Err(0),
            None => Err(node.number),
        }
    }

    /// What the tests know a row by: `items[0].id = 1`, and `2:id = 1` on the second line of JSONL.
    pub(super) fn known(&self, place: usize) -> String {
        let value = self.drawn_count(place).unwrap_or_else(|| self.drawn_value(place));
        format!("{} = {value}", self.known_place(place))
    }

    /// Where the tests know a row to be.
    pub(super) fn known_place(&self, place: usize) -> String {
        let path = self.path(place);
        if !self.lines {
            return path;
        }
        let line = self.holders(place).last().unwrap_or(place);
        format!("{}:{path}", self.nodes[line].number)
    }
}

/// Whether a name follows a dot in a path as it is.
fn is_identifier(name: &str) -> bool {
    let is_mark = |c: char| matches!(c, '_' | '$');
    let mut characters = name.chars();
    characters.next().is_some_and(|c| c.is_alphabetic() || is_mark(c))
        // Other numbers, as the `²` of `m²`, are in no name.
        && characters.all(|c| c.is_alphabetic() || matches!(c, '0'..='9' | '０'..='９') || is_mark(c))
}

/// The characters of a text: of what is between the quotes of a string, when it is `escaped`.
fn characters(text: &str, escaped: bool) -> impl Iterator<Item = char> {
    let mut rest = text.chars();
    std::iter::from_fn(move || {
        let c = rest.next()?;
        if c != '\\' || !escaped {
            return Some(c);
        }
        Some(match rest.next()? {
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let first = code_unit(rest.as_str());
                rest = rest.as_str().get(4..).unwrap_or_default().chars();
                // A character past U+FFFF is written as two of them.
                let second = (rest.as_str().strip_prefix("\\u"))
                    .filter(|_| (0xd800..0xdc00).contains(&first))
                    .map(code_unit)
                    .filter(|second| (0xdc00..0xe000).contains(second));
                let code = match second {
                    Some(second) => {
                        rest = rest.as_str().get(6..).unwrap_or_default().chars();
                        0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                    }
                    None => first,
                };
                char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
            }
            other => other,
        })
    })
}

/// The four hexadecimal digits `text` starts with.
fn code_unit(text: &str) -> u32 {
    let digits = text.get(..4).unwrap_or_default();
    u32::from_str_radix(digits, 16).unwrap_or(0xfffd)
}

/// The first `most` of `characters` on one line, the control characters as JSON writes them. So are, in what is `quoted`,
/// the quotes, and the `\` that would be taken for the start of one.
fn drawn(characters: impl Iterator<Item = char>, quoted: bool, most: usize) -> String {
    let mut drawn = String::new();
    for (i, c) in characters.enumerate() {
        if i == most {
            drawn.push('…');
            break;
        }
        match c {
            '"' | '\\' if quoted => drawn.extend(['\\', c]),
            '\n' => drawn.push_str("\\n"),
            '\r' => drawn.push_str("\\r"),
            '\t' => drawn.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(drawn, "\\u{:04x}", u32::from(c));
            }
            c => drawn.push(c),
        }
    }
    drawn
}

/// How wide `text` is drawn at most, in the size of its letters: a half-width one is 0.6 of it or a little more (Menlo's
/// is 0.602) in the app's monospaced fonts, and an emoji 1.36 on macOS.
pub(super) fn width(text: impl IntoIterator<Item = char>) -> f32 {
    let wide = |c| match c {
        '\0'..='\x7f' => 0.605,
        '\u{231a}'..='\u{23ff}' | '\u{2600}'..='\u{27bf}' | '\u{2b1b}'..='\u{2b55}' | '\u{1f000}'..='\u{1faff}' => 1.4,
        _ => 1.,
    };
    text.into_iter().map(wide).sum()
}

/// Whether a row `room` wide ([`width`]) has less than all of what `drawn` is the start of.
pub(super) fn is_cut(drawn: &str, room: f32) -> bool {
    let ends = drawn.trim_end_matches('"').ends_with('…') && drawn.chars().count() > DRAWN_CHARACTERS;
    ends || width(drawn.chars()) > room
}

/// What is searched for in a name or in what a value says, and what is around it.
pub(super) struct Found {
    /// In the name, not in what the value says.
    pub(super) in_name: bool,
    /// Whether a row has what it is in in quotes.
    in_quotes: bool,
    /// Whether a row has the characters as JSON writes them, which they are not yet.
    escaped: bool,
    /// What is before it, from the start of the text or as much as a row has of it.
    before: Vec<char>,
    from_start: bool,
    found: Vec<char>,
    after: Vec<char>,
}

impl Found {
    /// `query`, which is folded, in the `characters` of a name; `escaped`: a row has them as JSON writes them.
    fn look(characters: Vec<char>, query: &str, escaped: bool) -> Option<Self> {
        let (characters, at, escaped) = match place_of(query, &characters) {
            Some(at) => (characters, at, escaped),
            None if query.contains('\\') => {
                let characters: Vec<char> = drawn(characters.into_iter(), escaped, usize::MAX).chars().collect();
                let at = place_of(query, &characters)?;
                (characters, at, false)
            }
            None => return None,
        };
        let from = at.start.saturating_sub(DRAWN_CHARACTERS);
        let to = characters.len().min(at.end + DRAWN_CHARACTERS);
        Some(Self {
            in_name: true,
            in_quotes: false,
            escaped,
            before: characters[from..at.start].to_vec(),
            from_start: from == 0,
            after: characters[at.end..to].to_vec(),
            found: characters[at].to_vec(),
        })
    }

    /// The text from a little before it, unless it is seen in the first `room` ([`width`]) of the whole.
    pub(super) fn seen_in(&self, room: f32) -> Option<String> {
        let wide = |characters: &[char]| width(self.drawn(characters.iter()).chars());
        let quote = if self.in_quotes { "\"" } else { "" };
        let (quoted, found) = (width(quote.chars()), wide(&self.found));
        let after = (wide(&self.after) + quoted).min(CUT);
        let from_start = self.from_start && self.before.len() + self.found.len() <= DRAWN_CHARACTERS;
        if from_start && quoted + wide(&self.before) + found + after <= room {
            return None;
        }
        // Between what is cut before it and after it.
        let mut left = room - 2. * CUT - found;
        let before = (self.before.iter().rev().take(BEFORE_FOUND))
            .take_while(|&&c| {
                left -= wide(&[c]);
                left >= 0.
            })
            .count();
        let start = self.before.len() - before;
        if self.from_start && start == 0 {
            return None;
        }
        let seen = self.before[start..].iter().chain(&self.found).chain(&self.after);
        Some(format!("…{}{quote}", self.drawn(seen)))
    }

    fn drawn<'a>(&self, characters: impl Iterator<Item = &'a char>) -> String {
        drawn(characters.copied(), self.escaped, usize::MAX)
    }
}

/// Whether `c` is one letter with the one before it: a mark, as those of kana are written apart.
fn joins(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{3099}' | '\u{309a}' | 'ﾞ' | 'ﾟ')
}

/// Where the first `query`, which is folded, is in `characters` once they are folded too.
fn place_of(query: &str, characters: &[char]) -> Option<Range<usize>> {
    let has = |characters: &[char]| fold(&characters.iter().collect::<String>()).contains(query);
    // Short of its marks, a letter would be another.
    let ends = |at: usize| characters.get(at).is_none_or(|&next| !joins(next));
    // A letter may be written as a few characters, which are the one only together.
    let overlap = 4 * query.chars().count();
    let at_once = LOOKED_IN.max(overlap);
    let (start, end) = (0..characters.len())
        .step_by(at_once)
        .map(|start| {
            let end = characters.len().min(start + at_once + overlap);
            (start, (end..=characters.len()).find(|&end| ends(end)).unwrap_or(end))
        })
        .find(|&(start, end)| has(&characters[start..end]))?;
    let ends: Vec<usize> = (start + 1..=end).filter(|&end| ends(end)).collect();
    let end = *ends.get(ends.partition_point(|&end| !has(&characters[start..end])))?;
    let starts: Vec<usize> = (start..end).collect();
    let after = starts.partition_point(|&first| has(&characters[first..end]));
    Some(*starts.get(after.checked_sub(1)?)?..end)
}
