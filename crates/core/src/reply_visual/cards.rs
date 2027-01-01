// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards an agent places in its reply with a ticket (`[g2:6tqf2d]`), written in G2RUSL (4rtofl/Gasho.Epic#1460):
//! what of them is only calculated. The trial feature `g2rusl`'s: Gasho Canary's alone.
//!
//! - this: the lines of a paragraph that are tickets.
//! - [`layout`]: what of a card goes beside what, and whether two of its trees are laid out alike.
//! - [`path`]: a path as SVG writes it.
//! - [`scene`]: its solids as triangles, and where they are on their picture; [`pace`]: how finely that is drawn.
//! - [`seen`]: what of a path can be seen.
//! - [`sound`]: the waves of a sound, with no device.
//! - [`ticks`]: the numbers along the sides of a plot.
//! - [`follow`]: numbers that go to where they are set little by little.

pub mod follow;
pub mod layout;
pub mod pace;
pub mod path;
pub mod scene;
pub mod seen;
pub mod sound;
pub mod ticks;

use crate::markdown::js_space;

/// The ticket of a line that has it alone, the spaces around it aside: 6 letters and digits.
pub fn ticket_of(line: &str) -> Option<&str> {
    let ticket = line.trim_matches(js_space).strip_prefix("[g2:")?.strip_suffix(']')?;
    (ticket.len() == 6 && ticket.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(ticket)
}

/// What a span of a paragraph is to [`cut`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Written<'a> {
    Break,
    Text(&'a str),
    /// Code, a link and the others, which no ticket has in it.
    Other,
}

/// A paragraph cut at its tickets.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut<'a, S> {
    /// The lines between them, as they were.
    Lines(&'a [S]),
    Card(String),
}

/// `spans`, each `written` so, cut at the lines that are the ticket of a card there `is`: none where no line is, and the
/// paragraph is drawn as any other. A ticket of no card is a line as the others.
pub fn cut<S>(spans: &[S], written: impl Fn(&S) -> Written<'_>, is: impl Fn(&str) -> bool) -> Option<Vec<Cut<'_, S>>> {
    let mut cuts = Vec::new();
    // Those since the last card, from the first with something in it on.
    let mut lines = 0..0;
    let mut found = false;
    let mut start = 0;
    for line in spans.split(|span| written(span) == Written::Break) {
        let end = start + line.len();
        let words = line.iter().try_fold(String::new(), |words, span| match written(span) {
            Written::Text(text) => Some(words + text),
            _ => None,
        });
        if let Some(ticket) = words.as_deref().and_then(ticket_of).filter(|ticket| is(ticket)) {
            found = true;
            if !lines.is_empty() {
                cuts.push(Cut::Lines(&spans[lines]));
            }
            lines = 0..0;
            cuts.push(Cut::Card(ticket.to_owned()));
        } else {
            lines = if lines.is_empty() { start..end } else { lines.start..end };
        }
        start = end + 1;
    }
    if !lines.is_empty() {
        cuts.push(Cut::Lines(&spans[lines]));
    }
    found.then_some(cuts)
}
