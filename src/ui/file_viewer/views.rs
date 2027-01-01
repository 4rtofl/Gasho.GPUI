// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a CSV is as a table, a JSON as a tree, a Mermaid as a diagram and a
//! Jupyter Notebook as its cells: 「表示」 shows that and 「テキスト」 the text, in the Viewer and in the file panel. To add
//! one: its format in [`PANEL_FORMATS`], and what draws it, in [`View`].

use gasho_gpui::file_text::base_name;
use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Keystroke, ScrollHandle, SharedString, WeakEntity, Window, div,
    prelude::*, px,
};

use super::super::Root;
use super::super::dock_panel::DockView;
use super::super::focus_ring::watch_pointer;
use super::super::input::TextInput;
use super::super::tab_stops::{Stop, Stops};
use super::super::theme::{AMBER_400, MUTED_FG, RADIUS_XL, RED_400, SURFACE, TwText, border, rgb};
use super::diagram::{Reading, Saved, read_apart};
use super::diagram_pane::DiagramPane;
use super::formats::{Contents, Format, Reads};
use super::grid::{self, Keys, TablePane};
use super::json::{Document, Tree};
use super::json_pane::{JsonPane, Place};
use super::mermaid;
use super::notebook::Notebook;
use super::notebook_pane::NotebookPane;
use super::table::Table;
use super::text::scroll_by_keystroke;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them. A Mermaid, which may do either,
/// is read by a process of its own there too.
const PANEL_FORMATS: [&str; 6] = ["csv", "tsv", "json", "jsonl", "notebook", mermaid::FORMAT];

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
    /// A diagram, which is moved rather than scrolled.
    Diagram(Entity<DiagramPane>),
    /// Its text is picked out with the mouse, as that of a Markdown is.
    Notebook {
        pane: Entity<NotebookPane>,
        /// What has the keys in the Viewer once the text is pressed.
        focus: FocusHandle,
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

    /// `root` draws its Markdown and its code.
    pub(super) fn notebook(notebook: Notebook, place: Place, root: WeakEntity<Root>, cx: &mut App) -> Self {
        let pane = cx.new(|cx| NotebookPane::new(notebook, place, root, cx));
        let cells = pane.read(cx);
        let (focus, scroll) = (cells.focus().clone(), cells.scroll().clone());
        View::Notebook { pane, focus, scroll }
    }

    pub(super) fn as_table(&self) -> Option<&Entity<TablePane>> {
        match self {
            View::Table { table, .. } => Some(table),
            View::Tree { .. } | View::Notebook { .. } | View::Diagram(_) => None,
        }
    }

    pub(super) fn field(&self) -> Option<&Entity<TextInput>> {
        match self {
            View::Tree { search, .. } => Some(search),
            View::Table { .. } | View::Notebook { .. } | View::Diagram(_) => None,
        }
    }

    /// What the keys that scroll a page scroll, of one that takes none of them itself.
    fn scroll(&self) -> Option<&ScrollHandle> {
        match self {
            View::Tree { scroll, .. } | View::Notebook { scroll, .. } => Some(scroll),
            View::Table { .. } | View::Diagram(_) => None,
        }
    }

    /// Whether the text of it pressed has the keys.
    pub(super) fn text_focused(&self, window: &Window) -> bool {
        matches!(self, View::Notebook { focus, .. } if focus.is_focused(window))
    }

    /// What is picked of its text, to be copied.
    pub(super) fn picked(&self, cx: &App) -> Option<String> {
        match self {
            View::Notebook { pane, .. } => pane.read(cx).picked(),
            View::Table { .. } | View::Tree { .. } | View::Diagram(_) => None,
        }
    }

    /// The keys that scroll a page in a browser scroll it, but Space while it presses the button that has the focus
    /// (`on_button`), and, where its text is picked out, Ctrl+A (⌘A) picks all of that: whether `keystroke` was one of
    /// them.
    pub(super) fn key(&self, keystroke: &Keystroke, on_button: bool, cx: &mut App) -> bool {
        let modifiers = keystroke.modifiers;
        match self {
            View::Notebook { pane, .. }
                if keystroke.key == "a" && modifiers.secondary(cx) && !modifiers.alt && !modifiers.shift =>
            {
                pane.update(cx, NotebookPane::pick_all);
                true
            }
            _ => (self.scroll()).is_some_and(|scroll| scroll_by_keystroke(scroll, keystroke, on_button)),
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyElement {
        match self {
            View::Table { table, stop } => grid::with_keys(table, stop).into_any_element(),
            View::Tree { pane, .. } => pane.clone().into_any_element(),
            View::Diagram(pane) => pane.clone().into_any_element(),
            View::Notebook { pane, .. } => pane.clone().into_any_element(),
        }
    }
}

/// What came of saving a diagram.
pub(super) fn outcome(saved: &Saved) -> Div {
    let (said, color) = match saved {
        Ok(said) => (said, MUTED_FG()),
        Err(said) => (said, rgb(RED_400)),
    };
    div()
        .debug_selector(|| "diagram-saved".into())
        .flex_none()
        .tw_text_xs()
        .text_color(color)
        .child(said.clone())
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
    /// What that file was drawn as last, also while its text is no table, no JSON or no notebook: written anew, it is
    /// empty at first, and it may be written in parts, or saved with a mistake.
    view: Option<View>,
    is_drawn: bool,
    /// Why the text is shown only as one.
    why: Option<SharedString>,
    /// While it is read by a process of its own. What was read of the same file before is shown until then.
    reading: Option<Reading>,
    /// What came of saving a diagram while the panel shows the file at a path. The conversation may not be there to say
    /// it, and the diagram may be shown as its text by then, or be another.
    pub(super) saved: Option<(String, Saved)>,
}

impl PanelView {
    /// The panel, the parts of which that the keys come to are `stops` and which scrolls by `scroll`, has the text of the
    /// file at `path`, or none; `root` draws the Markdown and the code of a notebook. The same as before is left as it
    /// is, and so is as much as there is of it in the same file written since.
    pub(in crate::ui) fn read(
        &mut self,
        path: &str,
        text: Option<&SharedString>,
        stops: &Stops,
        scroll: &ScrollHandle,
        root: &WeakEntity<Root>,
        cx: &mut Context<DockView>,
    ) {
        if self.saved.as_ref().is_some_and(|(of, _)| of != path) {
            self.saved = None;
        }
        let format = Format::of(path).filter(|format| PANEL_FORMATS.contains(&format.id));
        let Some((format, text)) = format.zip(text) else {
            *self = Self {
                saved: self.saved.take(),
                ..Self::default()
            };
            return;
        };
        let same = |(read_path, read): &(String, SharedString)| read_path == path && read == text;
        if self.of.as_ref().is_some_and(same) {
            return;
        }
        if self.of.as_ref().is_some_and(|(read_path, _)| read_path != path) {
            self.view = None;
        }
        if format.id == mermaid::FORMAT {
            let place = Place {
                stops: stops.clone(),
                within: Some(scroll.clone()),
            };
            self.read_diagram(path, text, place, cx);
            self.of = Some((path.to_owned(), text.clone()));
            return;
        }
        self.reading = None;
        let Reads::Whole(read) = format.reads else {
            *self = Self::default();
            return;
        };
        let read = read(text.as_bytes().to_vec(), 0);
        self.is_drawn = matches!(read, Contents::Table(_) | Contents::Json(_) | Contents::Notebook(_));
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
            Contents::Notebook(notebook) => match &self.view {
                Some(View::Notebook { pane, .. }) => pane.update(cx, |pane, cx| pane.read_again(notebook, cx)),
                _ => {
                    let place = Place {
                        stops: stops.clone(),
                        within: Some(scroll.clone()),
                    };
                    self.view = Some(View::notebook(notebook, place, root.clone(), cx));
                }
            },
            _ => {}
        }
        self.of = Some((path.to_owned(), text.clone()));
    }

    fn read_diagram(&mut self, path: &str, text: &SharedString, place: Place, cx: &Context<DockView>) {
        if !self.of.as_ref().is_some_and(|(read_path, _)| read_path == path) || text.trim().is_empty() {
            self.is_drawn = false;
            self.why = None;
        }
        let name = SharedString::from(base_name(path).to_owned());
        self.reading = (!text.trim().is_empty()).then(|| {
            read_apart(text.clone(), cx, move |dock: &mut DockView, read, cx| {
                let view = &mut dock.files.view;
                view.reading = None;
                view.is_drawn = read.is_ok();
                view.why = read.as_ref().err().map(|why| why.said().into());
                if let Ok(drawing) = read {
                    if let Some(View::Diagram(pane)) = &view.view {
                        pane.update(cx, |pane, cx| pane.read_again(drawing, cx));
                    } else {
                        let root = dock.root.clone();
                        let pane = cx.new(|cx| DiagramPane::new(drawing, name, root, place, cx));
                        view.view = Some(View::Diagram(pane));
                    }
                }
                cx.notify();
            })
        });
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
        self.is_drawn || self.is_read_first()
    }

    /// Whether it is being read, and nothing was read of the file before.
    fn is_read_first(&self) -> bool {
        self.reading.is_some() && !self.is_drawn && self.why.is_none()
    }

    /// What is picked of the text of what it is drawn as.
    pub(in crate::ui) fn picked_text(&self, cx: &App) -> Option<String> {
        self.view()?.picked(cx)
    }

    /// Lets go of what is picked of it.
    pub(in crate::ui) fn let_go(&self, cx: &mut App) {
        if let Some(View::Notebook { pane, .. }) = &self.view {
            pane.update(cx, |pane, cx| {
                if pane.let_go() {
                    cx.notify();
                }
            });
        }
    }

    /// What the text is drawn as, in a box at most `height` high, which it scrolls in.
    pub(in crate::ui) fn render(&self, height: f32) -> Option<AnyElement> {
        if self.is_read_first() {
            let said = div()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(SharedString::from(i18n::text("viewer-diagram-reading")));
            return Some(said.into_any_element());
        }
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

    /// What came of saving a diagram, under the file at `path`.
    pub(in crate::ui) fn said(&self, path: &str) -> Option<AnyElement> {
        let (_, saved) = self.saved.as_ref().filter(|(of, _)| of == path)?;
        let said = outcome(saved).px_4().py_2().border_t_1().border_color(border());
        Some(said.into_any_element())
    }
}
