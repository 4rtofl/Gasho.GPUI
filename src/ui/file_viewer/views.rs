// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a CSV is as a table and a JSON as a tree: 「表示」 shows that and
//! 「テキスト」 the text, in the Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what
//! draws it, in [`View`].

use gpui::{AnyElement, App, Div, Entity, ScrollHandle, SharedString, Window, div, prelude::*, px};

use super::super::focus_ring::watch_pointer;
use super::super::input::TextInput;
use super::super::tab_stops::{Stop, Stops};
use super::super::theme::{AMBER_400, RADIUS_XL, SURFACE, TwText, border, rgb};
use super::formats::{Contents, Format, Reads};
use super::grid::{self, Keys, TablePane};
use super::json::{Document, Tree};
use super::json_pane::{JsonPane, Place};
use super::table::Table;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them.
const PANEL_FORMATS: [&str; 4] = ["csv", "tsv", "json", "jsonl"];

/// What a file is drawn as.
pub(super) enum View {
    Table {
        table: Entity<TablePane>,
        /// Where the keys come to it.
        stop: Stop,
    },
    Tree {
        pane: Entity<JsonPane>,
        /// The field it has.
        search: Entity<TextInput>,
        /// What it scrolls by.
        scroll: ScrollHandle,
    },
}

impl View {
    pub(super) fn table(table: Table, keys: Keys, cx: &mut App) -> Self {
        View::Table {
            stop: keys.table(cx),
            table: cx.new(|_| TablePane::new(table, None, keys)),
        }
    }

    pub(super) fn json(document: Document, place: Place, cx: &mut App) -> Self {
        let pane = cx.new(|cx| JsonPane::new(Tree::new(document), place, cx));
        Self::tree(pane, cx)
    }

    fn tree(pane: Entity<JsonPane>, cx: &App) -> Self {
        let tree = pane.read(cx);
        let (search, scroll) = (tree.search().clone(), tree.scroll().clone());
        View::Tree { pane, search, scroll }
    }

    pub(super) fn as_table(&self) -> Option<&Entity<TablePane>> {
        match self {
            View::Table { table, .. } => Some(table),
            View::Tree { .. } => None,
        }
    }

    pub(super) fn field(&self) -> Option<&Entity<TextInput>> {
        match self {
            View::Tree { search, .. } => Some(search),
            View::Table { .. } => None,
        }
    }

    /// What the keys that scroll a page scroll, of one that takes none of them itself.
    pub(super) fn scroll(&self) -> Option<&ScrollHandle> {
        match self {
            View::Tree { scroll, .. } => Some(scroll),
            View::Table { .. } => None,
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyElement {
        match self {
            View::Table { table, stop } => grid::with_keys(table, stop).into_any_element(),
            View::Tree { pane, .. } => pane.clone().into_any_element(),
        }
    }
}

/// Why a text is shown only as one, over it.
pub(super) fn only_text(why: &SharedString) -> Div {
    let selector = format!("file-only-text {why}");
    div()
        .debug_selector(move || selector)
        .flex_none()
        .tw_text_sm()
        .text_color(rgb(AMBER_400))
        .child(why.clone())
}

/// What the text open in the file panel is drawn as.
#[derive(Default)]
pub(in crate::ui) struct PanelView {
    /// The file's path and its text, as they were read.
    of: Option<(String, SharedString)>,
    /// What that file was drawn as last, also while its text is no table or no JSON: written anew, it is empty at first,
    /// and it may be written in parts, or saved with a mistake.
    view: Option<View>,
    is_drawn: bool,
    /// Why the text is shown only as one.
    why: Option<SharedString>,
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
        cx: &mut App,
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
        self.is_drawn = matches!(read, Contents::Table(_) | Contents::Json(_));
        self.why = match &read {
            Contents::OnlyText { why, .. } => Some(why.said().into()),
            _ => None,
        };
        match read {
            Contents::Table(table) => match self.view.as_ref().and_then(View::as_table) {
                Some(pane) => pane.update(cx, |pane, cx| pane.read_again(table, cx)),
                None => {
                    let keys = Keys {
                        stops: stops.clone(),
                        within: Some(scroll.clone()),
                        over_tabs: false,
                        beside_list: false,
                    };
                    self.view = Some(View::table(table, keys, cx));
                }
            },
            Contents::Json(document) => match &self.view {
                Some(View::Tree { pane, .. }) => {
                    pane.update(cx, |pane, cx| pane.read_again(Tree::new(document), cx));
                }
                _ => {
                    let place = Place {
                        stops: stops.clone(),
                        within: Some(scroll.clone()),
                    };
                    self.view = Some(View::json(document, place, cx));
                }
            },
            _ => {}
        }
        self.of = Some((path.to_owned(), text.clone()));
    }

    /// What is drawn of the text now.
    pub(super) fn view(&self) -> Option<&View> {
        self.view.as_ref().filter(|_| self.is_drawn)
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
        let view = self.view()?;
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

    /// Why it is shown only as a text.
    pub(in crate::ui) fn only_text(&self) -> Option<AnyElement> {
        Some(only_text(self.why.as_ref()?).into_any_element())
    }
}
