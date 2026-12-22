// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a CSV is as a table: 「表示」 shows that and 「テキスト」 the text, in
//! the Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what draws it, in [`View`].

use std::sync::Arc;

use gpui::{AnyElement, AnyView, App, Context, FocusHandle, SharedString, Window, div, prelude::*, px};

use super::super::Root;
use super::super::theme::{RADIUS_XL, SURFACE, border};
use super::database::DatabasePane;
use super::formats::{Contents, Format};
use super::grid::TablePane;
use super::sqlite::DatabaseTable;
use super::table::Table;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them.
const PANEL_FORMATS: [&str; 2] = ["csv", "tsv"];

/// What a file is drawn as.
pub(super) struct View {
    drawn: AnyView,
    /// Has the keys once it is pressed.
    focus: FocusHandle,
}

impl View {
    pub(super) fn table(table: Table, cx: &mut App) -> Self {
        let pane = cx.new(|cx| TablePane::new(table, cx));
        Self {
            focus: pane.read(cx).focus().clone(),
            drawn: pane.into(),
        }
    }

    /// The database `bytes`, read by `format`, of the tables `tables`; `wal`, in WAL mode.
    pub(super) fn database(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        tables: Vec<DatabaseTable>,
        wal: bool,
        cx: &mut App,
    ) -> Self {
        let pane = cx.new(|cx| DatabasePane::new(format, bytes, tables, wal, cx));
        Self {
            focus: pane.read(cx).focus().clone(),
            drawn: pane.into(),
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyView {
        self.drawn.clone()
    }

    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }
}

/// What the text open in the file panel is drawn as.
#[derive(Default)]
pub(in crate::ui) struct PanelView {
    /// The file's path and its text, as they were read.
    of: Option<(String, SharedString)>,
    view: Option<View>,
}

impl PanelView {
    /// The panel has the text of the file at `path`, or none. The same as before is left as it is.
    pub(in crate::ui) fn read(&mut self, path: &str, text: Option<&SharedString>, cx: &mut Context<Root>) {
        let format = Format::of(path).filter(|format| PANEL_FORMATS.contains(&format.id));
        let Some((format, text)) = format.zip(text) else {
            *self = Self::default();
            return;
        };
        let same = |(read_path, read): &(String, SharedString)| read_path == path && read == text;
        if self.of.as_ref().is_some_and(same) {
            return;
        }
        self.view = match (format.read)(text.as_bytes().to_vec(), 0) {
            Contents::Table(table) => Some(View::table(table, cx)),
            _ => None,
        };
        self.of = Some((path.to_owned(), text.clone()));
    }

    pub(super) fn view(&self) -> Option<&View> {
        self.view.as_ref()
    }

    pub(in crate::ui) fn is_drawn(&self) -> bool {
        self.view.is_some()
    }

    /// What the text is drawn as, in a box at most `height` high, which it scrolls in.
    pub(in crate::ui) fn render(&self, height: f32) -> Option<AnyElement> {
        let view = self.view()?;
        Some(
            div()
                .debug_selector(|| "panel-file-view".into())
                .max_h(px(height))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .child(view.drawn())
                .into_any_element(),
        )
    }
}
