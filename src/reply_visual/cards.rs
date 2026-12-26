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
//! - [`ticks`]: the numbers along the sides of a plot.
//! - [`follow`]: numbers that go to where they are set little by little.
//! - [`sound`]: the waves of its sound.

pub mod follow;
pub mod layout;
pub mod pace;
pub mod path;
pub mod scene;
pub mod seen;
pub mod sound;
#[cfg(test)]
mod tests;
pub mod ticks;

use crate::markdown::{Inline, js_space};

/// The ticket of a line that has it alone, the spaces around it aside: 6 letters and digits.
pub fn ticket_of(line: &str) -> Option<&str> {
    let ticket = line.trim_matches(js_space).strip_prefix("[g2:")?.strip_suffix(']')?;
    (ticket.len() == 6 && ticket.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(ticket)
}

/// A paragraph cut at its tickets.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    /// The lines between them, as they were.
    Lines(Vec<Inline>),
    Card(String),
}

/// `spans` cut at the lines that are the ticket of a card there `is`: none where no line is, and the paragraph is drawn
/// as any other. A ticket of no card is a line as the others.
pub fn cut(spans: &[Inline], is: impl Fn(&str) -> bool) -> Option<Vec<Cut>> {
    let mut cuts = Vec::new();
    let mut lines: Vec<Inline> = Vec::new();
    let mut found = false;
    for line in spans.split(|span| *span == Inline::Break) {
        let words = line.iter().try_fold(String::new(), |words, span| match span {
            Inline::Text(text) => Some(words + text),
            _ => None,
        });
        if let Some(ticket) = words.as_deref().and_then(ticket_of).filter(|ticket| is(ticket)) {
            found = true;
            if !lines.is_empty() {
                cuts.push(Cut::Lines(std::mem::take(&mut lines)));
            }
            cuts.push(Cut::Card(ticket.to_owned()));
        } else {
            if !lines.is_empty() {
                lines.push(Inline::Break);
            }
            lines.extend_from_slice(line);
        }
    }
    if !lines.is_empty() {
        cuts.push(Cut::Lines(lines));
    }
    found.then_some(cuts)
}
