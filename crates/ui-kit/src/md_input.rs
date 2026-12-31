// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The lines of the message box as its Markdown is drawn ([`gasho_gpui_primitives::md_looks`]): each line of the
//! text with its hidden marks left out, a list's mark drawn as "•", and room on each side of inline code, and the way
//! between an offset of the text and one of what is drawn.

use std::ops::Range;

use gasho_gpui_primitives::md_looks::{self, LineStyle, Look, Style};

use crate::reading;

/// The room on each side of inline code, here and in the conversation (gasho-web's `padding: 0.125rem 0.375rem` and
/// `px-1.5`): a thin and a four-per-em space, 6px at 14px. A run's font size cannot change inside a line in GPUI, so its
/// padding is spaces in what is drawn.
pub const CODE_ROOM: &str = "\u{2009}\u{2005}";

/// [`CODE_ROOM`] before and after inline code in a text with letters read from the right, with the marks that keep the
/// code from left to right in it: `f()` would have its brackets on the left. Where the code ends a line, its last mark
/// but one keeps the room on its right: spaces at the end of a line go to where the line ends (rule L1 of UAX #9).
pub const CODE_OPEN: &str = "\u{2066}\u{2009}\u{2005}";
pub const CODE_CLOSE: &str = "\u{2009}\u{2005}\u{200e}\u{2069}";

/// What is drawn before and after inline code in a text, `from_right` with letters read from the right.
pub fn code_rooms(from_right: bool) -> (&'static str, &'static str) {
    if from_right {
        (CODE_OPEN, CODE_CLOSE)
    } else {
        (CODE_ROOM, CODE_ROOM)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Drawn as typed.
    Same,
    /// Not drawn.
    Hidden,
    /// Drawn as "•".
    Bullet,
    /// Drawn, with nothing of the text: room around inline code.
    Room,
}

/// A part of a line: where it is in the line's text and in what is drawn of it (both UTF-8 bytes from the line's
/// start).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seg {
    text: Range<usize>,
    shown: Range<usize>,
    kind: Kind,
}

/// How a part of what is drawn looks, besides its line's style.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Marks {
    pub strong: bool,
    pub emphasis: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub link: bool,
    pub bullet: bool,
}

/// One line of the text as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DisplayLine {
    /// Its length in the text, without the line break.
    pub len: usize,
    pub shown: String,
    segs: Vec<Seg>,
    pub style: LineStyle,
    /// The parts of what is drawn that are marked, in order and apart.
    pub marks: Vec<(Range<usize>, Marks)>,
    /// Inline code with its room, on a rounded ground.
    pub grounds: Vec<Range<usize>>,
}

impl DisplayLine {
    /// Where an offset of the line's text is drawn. One in a hidden mark is drawn where the mark would be.
    pub fn to_shown(&self, offset: usize) -> usize {
        for seg in &self.segs {
            match seg.kind {
                Kind::Same if offset <= seg.text.end => {
                    return seg.shown.start + offset.saturating_sub(seg.text.start);
                }
                Kind::Hidden | Kind::Bullet if offset < seg.text.end => {
                    return if offset == seg.text.start {
                        seg.shown.start
                    } else {
                        seg.shown.end
                    };
                }
                _ => {}
            }
        }
        self.shown.len()
    }

    /// The offset of the line's text that a place in what is drawn is at.
    pub fn to_text(&self, shown: usize) -> usize {
        for seg in &self.segs {
            if shown > seg.shown.end || (shown == seg.shown.end && seg.kind != Kind::Same) {
                continue;
            }
            return match seg.kind {
                Kind::Same => seg.text.start + (shown - seg.shown.start),
                Kind::Room => seg.text.start,
                Kind::Hidden | Kind::Bullet => {
                    if shown == seg.shown.start {
                        seg.text.start
                    } else {
                        seg.text.end
                    }
                }
            };
        }
        self.len
    }
}

/// The lines of `text` as `looks` draws them.
pub(super) fn display_lines(text: &str, looks: &[Look]) -> Vec<DisplayLine> {
    let mut hides: Vec<Range<usize>> = Vec::new();
    let mut bullets: Vec<Range<usize>> = Vec::new();
    let mut marks: Vec<(Range<usize>, Style)> = Vec::new();
    for look in looks {
        match look {
            Look::Hide(r) => hides.push(r.clone()),
            Look::Bullet(r) => bullets.push(r.clone()),
            Look::Mark(r, s) => marks.push((r.clone(), *s)),
            Look::Line(..) => {}
        }
    }
    hides.sort_by_key(|r| r.start);
    let styles = md_looks::line_styles(looks);
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.split('\n') {
        let end = start + line.len();
        let style = styles
            .binary_search_by_key(&start, |(at, _)| *at)
            .map(|i| styles[i].1)
            .unwrap_or_default();
        lines.push(display_line(text, start..end, style, &hides, &bullets, &marks));
        start = end + 1;
    }
    lines
}

fn display_line(
    text: &str,
    line: Range<usize>,
    style: LineStyle,
    hides: &[Range<usize>],
    bullets: &[Range<usize>],
    marks: &[(Range<usize>, Style)],
) -> DisplayLine {
    let local = |r: &Range<usize>| -> Option<Range<usize>> {
        let (from, to) = (r.start.max(line.start), r.end.min(line.end));
        (from < to || (from == to && r.start == r.end && line.contains(&from)))
            .then(|| from - line.start..to - line.start)
    };
    // What changes the drawing: hidden parts, bullets, and the edges of inline code (for its room).
    let mut cuts: Vec<(Range<usize>, Kind)> = Vec::new();
    for r in hides.iter().filter_map(local) {
        cuts.push((r, Kind::Hidden));
    }
    for r in bullets.iter().filter_map(local) {
        cuts.push((r, Kind::Bullet));
    }
    let codes: Vec<Range<usize>> = marks
        .iter()
        .filter(|(_, s)| *s == Style::Code)
        .filter_map(|(r, _)| local(r))
        .collect();
    for r in &codes {
        cuts.push((r.start..r.start, Kind::Room));
        cuts.push((r.end..r.end, Kind::Room));
    }
    cuts.sort_by_key(|(r, kind)| (r.start, *kind != Kind::Room || r.start != r.end));
    let source = &text[line.clone()];
    let (open, close) = code_rooms(reading::has_right_to_left(source));
    let mut segs = Vec::new();
    let mut shown = String::new();
    let mut at = 0;
    let mut room_at = Vec::new();
    for (r, kind) in cuts {
        if r.start < at {
            // Inside a part already cut: a hidden part overlaps another.
            if r.end > at && kind == Kind::Hidden {
                segs.push(Seg {
                    text: at..r.end,
                    shown: shown.len()..shown.len(),
                    kind,
                });
                at = r.end;
            }
            continue;
        }
        if r.start > at {
            let from = shown.len();
            shown.push_str(&source[at..r.start]);
            segs.push(Seg {
                text: at..r.start,
                shown: from..shown.len(),
                kind: Kind::Same,
            });
        }
        let from = shown.len();
        match kind {
            Kind::Hidden => {}
            Kind::Bullet => shown.push('•'),
            Kind::Room => {
                shown.push_str(if room_at.len() % 2 == 0 { open } else { close });
                room_at.push(from..shown.len());
            }
            Kind::Same => unreachable!(),
        }
        segs.push(Seg {
            text: r.clone(),
            shown: from..shown.len(),
            kind,
        });
        at = r.end;
    }
    if at < source.len() || segs.is_empty() {
        let from = shown.len();
        shown.push_str(&source[at..]);
        segs.push(Seg {
            text: at..source.len(),
            shown: from..shown.len(),
            kind: Kind::Same,
        });
    }
    let mut out = DisplayLine {
        len: source.len(),
        shown,
        segs,
        style,
        marks: Vec::new(),
        grounds: Vec::new(),
    };
    // The grounds: from the room before each code to the room after it.
    for pair in room_at.chunks(2) {
        if let [open, close] = pair {
            out.grounds.push(open.start..close.end);
        }
    }
    // The marks of each part of what is drawn.
    let mut edges = vec![0, out.shown.len()];
    let shown_marks: Vec<(Range<usize>, Style)> = marks
        .iter()
        .filter_map(|(r, s)| local(r).map(|r| (out.to_shown(r.start)..out.to_shown(r.end), *s)))
        .collect();
    for (r, _) in &shown_marks {
        edges.extend([r.start, r.end]);
    }
    for g in &out.grounds {
        edges.extend([g.start, g.end]);
    }
    let bullets_shown: Vec<Range<usize>> = out
        .segs
        .iter()
        .filter(|s| s.kind == Kind::Bullet)
        .map(|s| s.shown.clone())
        .collect();
    for b in &bullets_shown {
        edges.extend([b.start, b.end]);
    }
    edges.sort_unstable();
    edges.dedup();
    for pair in edges.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if from >= to {
            continue;
        }
        let mut m = Marks::default();
        for (r, s) in &shown_marks {
            if r.start <= from && to <= r.end {
                match s {
                    Style::Strong => m.strong = true,
                    Style::Emphasis => m.emphasis = true,
                    Style::Strikethrough => m.strikethrough = true,
                    Style::Code => m.code = true,
                    Style::Link => m.link = true,
                }
            }
        }
        if out.grounds.iter().any(|g| g.start <= from && to <= g.end) {
            m.code = true;
        }
        if bullets_shown.iter().any(|b| b.start <= from && to <= b.end) {
            m.bullet = true;
        }
        if m != Marks::default() {
            out.marks.push((from..to, m));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, cursor: Option<usize>) -> Vec<DisplayLine> {
        let tree = md_looks::parse(text).unwrap();
        let selection = cursor.map(|at| at..at);
        display_lines(
            text,
            &md_looks::looks(&tree, text, selection.as_ref().map(std::slice::from_ref)),
        )
    }

    #[test]
    fn what_is_drawn_leaves_the_hidden_marks_out() {
        let text = "**太字** と `code`\n- 項目";
        let lines = lines(text, None);
        assert_eq!(lines[0].shown, format!("太字 と {CODE_ROOM}code{CODE_ROOM}"));
        assert_eq!(lines[1].shown, "• 項目");
        assert_eq!(lines[0].grounds.len(), 1);
        assert_eq!(
            lines[0].grounds[0],
            lines[0].shown.find(CODE_ROOM).unwrap()..lines[0].shown.len()
        );
        let strong = lines[0].marks.iter().find(|(_, m)| m.strong).unwrap();
        assert_eq!(&lines[0].shown[strong.0.clone()], "太字");
        assert!(
            lines[1]
                .marks
                .iter()
                .any(|(r, m)| m.bullet && &lines[1].shown[r.clone()] == "•")
        );
    }

    #[test]
    fn inline_code_is_from_left_to_right_in_a_line_read_from_the_right() {
        let text = "يحذف `f()` الآن\nand `g()` too";
        let lines = lines(text, None);
        assert_eq!(lines[0].shown, format!("يحذف {CODE_OPEN}f(){CODE_CLOSE} الآن"));
        assert_eq!(lines[1].shown, format!("and {CODE_ROOM}g(){CODE_ROOM} too"));
    }

    #[test]
    fn offsets_go_between_the_text_and_what_is_drawn() {
        let text = "a **b** c";
        let line = &lines(text, None)[0];
        assert_eq!(line.shown, "a b c");
        // "a " is drawn as typed, "**" is not drawn, "b" is drawn after "a ".
        assert_eq!(line.to_shown(0), 0);
        assert_eq!(line.to_shown(2), 2);
        assert_eq!(line.to_shown(4), 2);
        assert_eq!(line.to_shown(5), 3);
        assert_eq!(line.to_shown(text.len()), line.shown.len());
        assert_eq!(line.to_text(2), 2, "the place before b is after a's space");
        assert_eq!(line.to_text(3), 5);
        assert_eq!(line.to_text(line.shown.len()), text.len());
        // The room of inline code is at the code's edge.
        let line = &lines("`x`", None)[0];
        assert_eq!(line.to_text(0), 1);
        assert_eq!(line.to_text(line.shown.len()), 3);
    }

    #[test]
    fn an_unmarked_line_is_drawn_as_typed() {
        let line = &lines("ただの文", None)[0];
        assert_eq!(line.shown, "ただの文");
        assert!(line.marks.is_empty());
        assert_eq!(line.to_shown(3), 3);
        assert_eq!(line.to_text(3), 3);
        assert_eq!(lines("", None)[0].shown, "");
    }
}
