// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a CSV is as a table: 「表示」 shows that and 「テキスト」 the text, in
//! the Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what draws it, in [`View`].

use gpui::{AnyElement, App, Context, Entity, ScrollHandle, SharedString, Window, div, prelude::*, px};

use super::super::Root;
use super::super::focus_ring::watch_pointer;
use super::super::tab_stops::{Stop, Stops};
use super::super::theme::{RADIUS_XL, SURFACE, border};
use super::formats::{Contents, Format, Reads};
use super::grid::{self, Keys, TablePane};
use super::table::Table;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them.
const PANEL_FORMATS: [&str; 2] = ["csv", "tsv"];

/// What a file is drawn as.
pub(super) struct View {
    table: Entity<TablePane>,
    /// Where the keys come to it.
    stop: Stop,
}

impl View {
    pub(super) fn table(table: Table, keys: Keys, cx: &mut App) -> Self {
        Self {
            stop: keys.table(cx),
            table: cx.new(|_| TablePane::new(table, None, keys)),
        }
    }

    pub(super) fn as_table(&self) -> &Entity<TablePane> {
        &self.table
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> impl IntoElement + use<> {
        grid::with_keys(&self.table, &self.stop)
    }
}

/// What the text open in the file panel is drawn as.
#[derive(Default)]
pub(in crate::ui) struct PanelView {
    /// The file's path and its text, as they were read.
    of: Option<(String, SharedString)>,
    /// What that file was drawn as last, also while its text is no table: written anew, it is empty at first.
    view: Option<View>,
    is_drawn: bool,
}

impl PanelView {
    /// The panel, the parts of which that the keys come to are `stops` and which scrolls by `scroll`, has the text of the
    /// file at `path`, or none. The same as before is left as it is, and so is as much as there is of it in the same file
    /// written since.
    pub(in crate::ui) fn read(
        &mut self,
        path: &str,
        text: Option<&SharedString>,
        stops: &Stops,
        scroll: &ScrollHandle,
        cx: &mut Context<Root>,
    ) {
        let format = Format::of(path).filter(|format| PANEL_FORMATS.contains(&format.id));
        let Some((format, text)) = format.zip(text) else {
            *self = Self::default();
            return;
        };
        let same = |(read_path, read): &(String, SharedString)| read_path == path && read == text;
        if self.of.as_ref().is_some_and(same) {
            return;
        }
        if self.of.as_ref().is_some_and(|(read_path, _)| read_path != path) {
            self.view = None;
        }
        let Reads::Whole(read) = format.reads else {
            *self = Self::default();
            return;
        };
        let read = read(text.as_bytes().to_vec(), 0);
        self.is_drawn = matches!(read, Contents::Table(_));
        if let Contents::Table(table) = read {
            match &self.view {
                Some(view) => view.as_table().update(cx, |pane, cx| pane.read_again(table, cx)),
                None => {
                    let keys = Keys {
                        stops: stops.clone(),
                        within: Some(scroll.clone()),
                        over_tabs: false,
                        beside_list: false,
                    };
                    self.view = Some(View::table(table, keys, cx));
                }
            }
        }
        self.of = Some((path.to_owned(), text.clone()));
    }

    /// Whether it has the focus, one of `stops`, the panel's.
    pub(super) fn has_keys(&self, stops: &Stops, window: &Window) -> bool {
        self.is_drawn() && grid::have_keys(stops, window)
    }

    pub(in crate::ui) fn is_drawn(&self) -> bool {
        self.is_drawn
    }

    /// What the text is drawn as, in a box at most `height` high, which it scrolls in.
    pub(in crate::ui) fn render(&self, height: f32) -> Option<AnyElement> {
        let view = self.view.as_ref().filter(|_| self.is_drawn)?;
        Some(
            // The panel lies over the conversation in a narrow window, and keeps the presses in it from the window's own.
            watch_pointer(div())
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
