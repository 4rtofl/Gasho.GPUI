// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The ":" list of the message box, as gasho-web's `lib/emoji.ts` has it: while a ":" and the start of a name are typed
//! before the cursor, the emoji that name could be, by the names GitHub and Slack give them ("smile", "tada", "+1").
//!
//! The names are gemoji 8.1.0's, the list gasho-web reads, kept in `emoji.tsv` (an emoji, a tab, and its names) so that
//! no crate is added for them. gemoji is under the MIT License:
//!
//! Copyright (c) 2014 Titus Wormer <tituswormer@gmail.com>
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
//! documentation files (the 'Software'), to deal in the Software without restriction, including without limitation the
//! rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
//! permit persons to whom the Software is furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
//! Software.
//!
//! THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
//! WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
//! COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
//! OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

use std::sync::OnceLock;

/// A ":" and the name typed after it, right before the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    /// Where the ":" is (a byte offset).
    pub from: usize,
    /// What follows it.
    pub name: String,
}

/// The ":" and the name being typed at the end of `before` (the text up to the cursor). The ":" is at the start of a line
/// or after a space, so that "12:30" and "https://" are not taken for names, and two characters of the name at least
/// are typed.
pub fn query(before: &str) -> Option<Query> {
    let name_from = before
        .char_indices()
        .rev()
        .take_while(|&(_, c)| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-'))
        .last()
        .map_or(before.len(), |(at, _)| at);
    let name = &before[name_from..];
    let from = before[..name_from].strip_suffix(':')?.len();
    let after_space = before[..from].chars().next_back().is_none_or(char::is_whitespace);
    (after_space && name.len() >= 2).then(|| Query {
        from,
        name: name.to_owned(),
    })
}

/// An emoji the typed name could be: by which of its names, and where in that name the typed text is (to underline it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub emoji: &'static str,
    pub name: &'static str,
    pub at: usize,
}

// The rows beyond these are reached by typing more of the name: two letters can match hundreds of emoji.
const MOST: usize = 50;

/// Each emoji with its names, in gemoji's order.
fn list() -> &'static [(&'static str, Vec<&'static str>)] {
    static LIST: OnceLock<Vec<(&'static str, Vec<&'static str>)>> = OnceLock::new();
    LIST.get_or_init(|| {
        include_str!("emoji.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(emoji, names)| (emoji, names.split(' ').collect()))
            .collect()
    })
}

/// The emoji with a name that starts with the typed text, then those with a part of a name that does (after "_" or "-":
/// "eyes" finds "heart_eyes"), each once, by the first of its names that does. Case is ignored. Each group has the
/// shorter names first, so that the name typed in full comes first ("heart" before "heart_eyes" and "hear_no_evil").
pub fn matches(typed: &str) -> Vec<Match> {
    let q = typed.to_lowercase();
    let mut found: Vec<(u8, Match)> = list()
        .iter()
        .filter_map(|(emoji, names)| {
            let mut best = None;
            for &name in names {
                if name.starts_with(&q) {
                    return Some((0, Match { emoji, name, at: 0 }));
                }
                if best.is_none() {
                    best = name
                        .match_indices(['_', '-'])
                        .map(|(at, _)| at + 1)
                        .find(|&at| name[at..].starts_with(&q))
                        .map(|at| (1, Match { emoji, name, at }));
                }
            }
            best
        })
        .collect();
    found.sort_by(|(ra, a), (rb, b)| {
        ra.cmp(rb)
            .then(a.name.len().cmp(&b.name.len()))
            .then(a.name.cmp(b.name))
    });
    found.into_iter().take(MOST).map(|(_, m)| m).collect()
}

/// The text and its cursor once `emoji` is put in place of the ":" and name before `cursor`; `None` when no name is
/// being typed there.
pub fn complete(text: &str, cursor: usize, emoji: &str) -> Option<(String, usize)> {
    let typed = query(text.get(..cursor)?)?;
    let put = format!("{}{emoji}{}", &text[..typed.from], &text[cursor..]);
    Some((put, typed.from + emoji.len()))
}
