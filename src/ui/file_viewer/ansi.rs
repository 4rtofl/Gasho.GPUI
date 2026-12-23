// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text written for a terminal, as a notebook keeps what its code wrote and the traceback of an error: its control
//! characters are read into the colors they ask for (SGR), and are otherwise left out.

use std::iter::Peekable;
use std::str::Chars;

use serde::{Deserialize, Serialize};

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
            '\u{1b}' => escape(&mut raw, &mut writer.style),
            '\n' => writer.end_line(),
            '\r' => writer.returned = true,
            '\t' => {
                for _ in 0..TAB - writer.column % TAB {
                    writer.write(' ');
                }
            }
            c if c.is_control() => {}
            c => writer.write(c),
        }
    }
    writer.written
}

#[derive(Default)]
struct Writer {
    written: Written,
    style: Style,
    /// Where the line being written starts in the text, and how many characters were written on it.
    line: usize,
    column: usize,
    /// It is back at the start of the line: what comes next is written over it, as a progress bar is.
    returned: bool,
}

impl Writer {
    fn write(&mut self, c: char) {
        let Written { text, marks } = &mut self.written;
        if std::mem::take(&mut self.returned) {
            text.truncate(self.line);
            while marks.last().is_some_and(|mark| mark.start >= self.line) {
                marks.pop();
            }
            self.column = 0;
        }
        self.column += 1;
        if self.column > MAX_COLUMNS {
            return;
        }
        let start = text.len();
        text.push(if self.column == MAX_COLUMNS { '…' } else { c });
        if self.style == Style::default() {
            return;
        }
        match marks.last_mut() {
            Some(mark) if mark.end == start && mark.style == self.style => mark.end = text.len(),
            _ => marks.push(Mark {
                start,
                end: text.len(),
                style: self.style,
            }),
        }
    }

    fn end_line(&mut self) {
        self.written.text.push('\n');
        self.line = self.written.text.len();
        self.column = 0;
        self.returned = false;
    }
}

/// Reads what follows an ESC, up to the end of its line at most: only the colors it asks for are taken of it.
fn escape(raw: &mut Peekable<Chars>, style: &mut Style) {
    let mut next = || raw.next_if(|&c| c != '\n');
    match next() {
        Some('[') => {
            let mut asked = String::new();
            while let Some(c) = next() {
                match c {
                    ' '..='?' => asked.push(c),
                    'm' => return style.change(&asked),
                    _ => return,
                }
            }
        }
        // A title or a link, up to a BEL or an ESC \.
        Some(']') => {
            while let Some(c) = next() {
                match c {
                    '\u{7}' => return,
                    '\u{1b}' => {
                        next();
                        return;
                    }
                    _ => {}
                }
            }
        }
        // The set of characters.
        Some('(' | ')') => {
            next();
        }
        _ => {}
    }
}

impl Style {
    /// As `asked`, the numbers of an SGR, changes it.
    fn change(&mut self, asked: &str) {
        let mut numbers = asked
            .split([';', ':'])
            .map(|number| number.parse().unwrap_or(if number.is_empty() { 0 } else { u8::MAX }));
        while let Some(number) = numbers.next() {
            match number {
                0 => *self = Self::default(),
                1 => self.bold = true,
                3 => self.italic = true,
                4 => self.underline = true,
                22 => self.bold = false,
                23 => self.italic = false,
                24 => self.underline = false,
                30..=37 => self.text = Some(Color::Indexed(number - 30)),
                38 => self.text = color(&mut numbers).or(self.text),
                39 => self.text = None,
                40..=47 => self.ground = Some(Color::Indexed(number - 40)),
                48 => self.ground = color(&mut numbers).or(self.ground),
                49 => self.ground = None,
                90..=97 => self.text = Some(Color::Indexed(number - 90 + 8)),
                100..=107 => self.ground = Some(Color::Indexed(number - 100 + 8)),
                _ => {}
            }
        }
    }
}

/// The color the numbers after a 38 or a 48 are: `5;n`, or `2;r;g;b`.
fn color(numbers: &mut impl Iterator<Item = u8>) -> Option<Color> {
    match numbers.next()? {
        5 => Some(Color::Indexed(numbers.next()?)),
        2 => Some(Color::Rgb(numbers.next()?, numbers.next()?, numbers.next()?)),
        _ => None,
    }
}
