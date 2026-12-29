// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A unified diff in a plugin's view: each file in a box of its own under its path, its lines with their numbers on
//! both sides, on the ground of what was added and removed. Only the lines in view are made.

use gasho_gpui::unified_diff::{File, Line, LineKind};
use gpui::{AnyElement, Rgba, div, prelude::*, px};

use super::super::detail::chat_px;
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::markdown_view::{expand_tabs, sideways_only};
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::touch::ScrollsAcross as _;
use super::{Drawing, NodeId};

const LINE_HEIGHT: f32 = 18.;
/// A digit's width at the lines' standard 12px, in the monospace font.
const DIGIT: f32 = 12. * 0.6;

/// What a line is drawn on, what it starts with, and its color.
fn look(kind: LineKind) -> (Option<Rgba>, &'static str, Rgba) {
    match kind {
        LineKind::Added => (Some(alpha(rgb(EMERALD_400), 0x1f)), "+", FOREGROUND()),
        LineKind::Removed => (Some(alpha(rgb(RED_400), 0x1f)), "-", FOREGROUND()),
        LineKind::Context => (None, " ", FOREGROUND()),
        LineKind::Hunk => (None, "", rgb(SKY_400)),
        LineKind::Note => (None, "", MUTED_FG()),
    }
}

/// `line`, `scale` times its standard size ([`Drawing::scale`]), after its numbers of `digits`.
fn line(line: &Line, digits: usize, scale: f32) -> AnyElement {
    let (ground, sign, color) = look(line.kind);
    let number = |number: Option<u32>| {
        div()
            .flex_none()
            .w(px(digits as f32 * DIGIT * scale + 8.))
            .flex()
            .justify_end()
            .text_color(SUBTLE_FG())
            .children(number.map(|number| number.to_string()))
    };
    let sign_color = match line.kind {
        LineKind::Added => rgb(EMERALD_400),
        LineKind::Removed => rgb(RED_400),
        _ => MUTED_FG(),
    };
    div()
        .w_full()
        .h(chat_px(LINE_HEIGHT, scale))
        .flex()
        .items_center()
        .pr(px(12.))
        .when_some(ground, |row, ground| row.bg(ground))
        // Lines alone, of which the diff does not say where they are, have no numbers.
        .when(digits > 0, |row| row.child(number(line.old)).child(number(line.new)))
        .child(
            div()
                .flex_none()
                .w(px(20.))
                .flex()
                .justify_center()
                .text_color(sign_color)
                .child(sign),
        )
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_color(color)
                .child(expand_tabs(&line.text)),
        )
        .into_any_element()
}

/// A file's path (after the one it had), and how many lines it gained and lost.
fn heading(file: &File, scale: f32) -> Option<impl IntoElement + use<>> {
    let path = file.path.clone()?;
    let named = match &file.from {
        Some(from) if *from != path => format!("{from} → {path}"),
        _ => path,
    };
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .border_b_1()
            .border_color(border())
            .bg(alpha(FOREGROUND(), 0x08))
            .tw_text_xs_by(scale)
            .child(icon("file", 14., MUTED_FG()))
            .child(div().flex_1().min_w_0().truncate().font_family(MONO).child(named))
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(EMERALD_400))
                    .child(format!("+{}", file.added)),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(RED_400))
                    .child(format!("−{}", file.removed)),
            ),
    )
}

/// How wide `text` is in the monospace font, in digits, its tabs as [`expand_tabs`] puts them.
fn columns(text: &str) -> usize {
    let mut wide = 0;
    let mut column = 0;
    for c in text.chars() {
        let (of_c, on) = match c {
            '\t' => (4 - column % 4, 4 - column % 4),
            c if c < '\u{1100}' => (1, 1),
            _ => (2, 1),
        };
        wide += of_c;
        column += on;
    }
    wide
}

impl Drawing {
    pub(super) fn diff(&self, id: NodeId, text: &str) -> AnyElement {
        let key = self.tree.state_key(id);
        let files = self.kept.diff_of(key, text);
        let scale = self.scale;
        let boxes = (0..files.len()).map(|n| {
            let file = &files[n];
            let digits = file.last_number().map_or(0, |last| last.to_string().len());
            let widest = (file.lines.iter().enumerate())
                .max_by_key(|(_, line)| columns(&line.text))
                .map_or(0, |(i, _)| i);
            let of = files.clone();
            let lines = lazy_rows(file.lines.len(), move |rows, _, _| {
                rows.map(|i| line(&of[n].lines[i], digits, scale)).collect()
            })
            .width_from(move |_, _| widest);
            let scroll = self.kept.scroll_of(key, n);
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .overflow_hidden()
                .children(heading(file, scale))
                .child(
                    div()
                        .id(self.id(&format!("diff{n}"), id))
                        .py(px(4.))
                        .font_family(MONO)
                        .text_size(chat_px(12., scale))
                        .line_height(chat_px(LINE_HEIGHT, scale))
                        .scroll_across()
                        .track_scroll(&scroll)
                        .map(sideways_only)
                        .child(lines)
                        .scrollbars()
                        .handle(&scroll),
                )
        });
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(boxes)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4rtofl/Gasho.GPUI#840 (4): only the lines added and removed are on a ground.
    #[test]
    fn only_added_and_removed_lines_are_on_a_ground() {
        let grounds = [
            LineKind::Added,
            LineKind::Removed,
            LineKind::Context,
            LineKind::Hunk,
            LineKind::Note,
        ]
        .map(|kind| look(kind).0.is_some());
        assert_eq!(grounds, [true, true, false, false, false]);
        assert_ne!(look(LineKind::Added).0, look(LineKind::Removed).0);
    }

    #[test]
    fn a_line_is_as_wide_as_its_tabs_are_drawn() {
        for text in ["", "ab", "\t\tab", "a\tb", "abcd\te"] {
            assert_eq!(columns(text), expand_tabs(text).len(), "{text:?}");
        }
        assert_eq!(columns("合掌"), 4);
    }
}
