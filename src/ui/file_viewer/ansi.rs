// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text written for a terminal, as a notebook keeps what its code wrote and the traceback of an error: its control
//! characters are read into the colors they ask for (SGR) and, on the line being written, into what is written over or
//! erased, as a progress bar does. The others are left out.

use std::iter::Peekable;
use std::str::{Chars, Split};

use serde::{Deserialize, Serialize};

use super::super::fonts::is_cjk;

/// The most characters of a line that are kept: a longer one, as of data on one line, takes long to lay out.
const MAX_COLUMNS: usize = 5_000;
const TAB: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Written {
    /// Its lines, each with its line break, with neither tabs nor control characters.
    pub(super) text: String,
    /// The parts in a style of their own, in order and apart. None goes over a line break.
    pub(super) marks: Vec<Mark>,
}

/// A part of a text, by where it is in it in bytes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Mark {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) style: Style,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Style {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) text: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) ground: Option<Color>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) bold: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) italic: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) underline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Color {
    /// One of the terminal's 256, the first 16 of which are its theme's.
    Indexed(u8),
    Rgb(u8, u8, u8),
}

pub(super) fn read(raw: &str) -> Written {
    let mut writer = Writer::default();
    let mut raw = raw.chars().peekable();
    while let Some(c) = raw.next() {
        match c {
            '\u{1b}' => writer.escape(&mut raw),
            '\n' => {
                writer.end_line();
                writer.written.text.push('\n');
            }
            '\r' => writer.go(0),
            '\u{8}' => writer.go(writer.at.saturating_sub(1)),
            '\t' => writer.tab(),
            c if c.is_control() => {}
            c => writer.write(c),
        }
    }
    writer.end_line();
    writer.written
}

#[derive(Default)]
struct Writer {
    written: Written,
    style: Style,
    /// The line being written, and where on it the next character goes: over what is there, once it went back.
    line: Vec<(char, Style)>,
    at: usize,
    /// How many characters of CJK there are before that.
    wide: usize,
}

impl Writer {
    fn write(&mut self, c: char) {
        if let Some(under) = self.line.get_mut(self.at) {
            *under = (c, self.style);
        } else if self.line.len() <= MAX_COLUMNS {
            // One more than are kept, to tell that there are.
            self.line.push((c, self.style));
        }
        self.at += 1;
        self.wide += usize::from(is_cjk(c));
    }

    /// Goes to `at` on the line.
    fn go(&mut self, at: usize) {
        let end = self.line.len();
        let over = &self.line[at.min(self.at).min(end)..at.max(self.at).min(end)];
        let wide = over.iter().filter(|(c, _)| is_cjk(*c)).count();
        self.wide = if at < self.at {
            self.wide.saturating_sub(wide)
        } else {
            self.wide + wide
        };
        self.at = at;
    }

    /// Writes as many spaces as come nearest to the next stop, a character of CJK being drawn about 5/3 as wide as another.
    fn tab(&mut self) {
        let left = 3 * TAB - (3 * self.at + 2 * self.wide) % (3 * TAB);
        for _ in 0..((left + 1) / 3).max(1) {
            self.write(' ');
        }
    }

    /// Adds the line to the text, without a line break.
    fn end_line(&mut self) {
        let Written { text, marks } = &mut self.written;
        if self.line.len() > MAX_COLUMNS {
            self.line.truncate(MAX_COLUMNS);
            self.line[MAX_COLUMNS - 1].0 = '…';
        }
        for (c, style) in self.line.drain(..) {
            let start = text.len();
            text.push(c);
            if style == Style::default() {
                continue;
            }
            match marks.last_mut() {
                Some(mark) if mark.end == start && mark.style == style => mark.end = text.len(),
                _ => marks.push(Mark {
                    start,
                    end: text.len(),
                    style,
                }),
            }
        }
        self.at = 0;
        self.wide = 0;
    }

    /// Reads what follows an ESC, up to the end of its line at most.
    fn escape(&mut self, raw: &mut Peekable<Chars>) {
        let mut next = || raw.next_if(|&c| c != '\n');
        // An ESC in one ends that, and is of the next.
        while let Some(kind) = next() {
            match kind {
                '\u{1b}' => {}
                '[' => {
                    let mut asked = String::new();
                    while let Some(c) = next() {
                        match c {
                            ' '..='?' => asked.push(c),
                            '\u{1b}' => break,
                            _ => return self.control(c, &asked),
                        }
                    }
                }
                // A title, a link or a picture, up to a BEL or an ESC \.
                ']' | 'P' | 'X' | '^' | '_' => {
                    while let Some(c) = next() {
                        match c {
                            '\u{7}' => return,
                            '\u{1b}' => break,
                            _ => {}
                        }
                    }
                }
                // The set of characters, say, up to what is neither a space nor a sign.
                ' '..='/' => {
                    while let Some(c) = next() {
                        match c {
                            ' '..='/' => {}
                            '\u{1b}' => break,
                            _ => return,
                        }
                    }
                }
                _ => return,
            }
        }
    }

    /// Does what the sequence that ends in `kind` asks of the line: its colors, a step back or to a column, and to erase
    /// what follows on it or all of it.
    fn control(&mut self, kind: char, asked: &str) {
        let count = asked.parse::<usize>().unwrap_or(1).max(1);
        match (kind, asked) {
            // With one of these before its numbers it is of the terminal's keys.
            ('m', _) if !asked.starts_with(['<', '=', '>', '?']) => self.style.change(asked),
            ('D', _) => self.go(self.at.saturating_sub(count)),
            ('G', _) => self.go((count - 1).min(self.line.len())),
            ('K', "" | "0") => self.line.truncate(self.at),
            ('K', "2") => {
                self.line.clear();
                self.at = 0;
                self.wide = 0;
            }
            _ => {}
        }
    }
}

impl Style {
    /// As `asked`, the numbers of an SGR, changes it. A number may have more of its own after a colon: `4:3` is an
    /// underline that waves.
    fn change(&mut self, asked: &str) {
        let mut asked = asked.split(';');
        while let Some(one) = asked.next() {
            let (code, more) = match one.split_once(':') {
                Some((code, more)) => (code, Some(more)),
                None => (one, None),
            };
            match number(code) {
                0 => *self = Self::default(),
                1 => self.bold = true,
                3 => self.italic = true,
                4 => self.underline = more != Some("0"),
                22 => self.bold = false,
                23 => self.italic = false,
                24 => self.underline = false,
                code @ 30..=37 => self.text = Some(Color::Indexed(code - 30)),
                38 => self.text = color(more, &mut asked).or(self.text),
                39 => self.text = None,
                code @ 40..=47 => self.ground = Some(Color::Indexed(code - 40)),
                48 => self.ground = color(more, &mut asked).or(self.ground),
                49 => self.ground = None,
                code @ 90..=97 => self.text = Some(Color::Indexed(code - 90 + 8)),
                code @ 100..=107 => self.ground = Some(Color::Indexed(code - 100 + 8)),
                _ => {}
            }
        }
    }
}

/// A number of an SGR: 0 when it is left out, and one that asks for nothing when it is none.
fn number(text: &str) -> u8 {
    text.parse().unwrap_or(if text.is_empty() { 0 } else { u8::MAX })
}

/// The color a 38 or a 48 asks for: `5;n` or `2;r;g;b` in the numbers after it, or the same in its own, `more`, where the
/// color's space, mostly empty, may come before the red.
fn color(more: Option<&str>, after: &mut Split<char>) -> Option<Color> {
    let Some(more) = more else {
        return match number(after.next()?) {
            5 => Some(Color::Indexed(number(after.next()?))),
            2 => Some(Color::Rgb(
                number(after.next()?),
                number(after.next()?),
                number(after.next()?),
            )),
            _ => None,
        };
    };
    let more: Vec<_> = more.split(':').map(number).collect();
    match more[..] {
        [5, n, ..] => Some(Color::Indexed(n)),
        [2, r, g, b] | [2, _, r, g, b, ..] => Some(Color::Rgb(r, g, b)),
        _ => None,
    }
}
