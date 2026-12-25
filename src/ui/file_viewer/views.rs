// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a JSON is as a tree: 「表示」 shows that and 「テキスト」 the text, in the
//! Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what draws it, in [`View`].

use gpui::{
    AnyElement, AnyView, App, Context, Div, Entity, FocusHandle, Keystroke, ScrollHandle, SharedString, Window, div,
    prelude::*, px,
};

use super::super::Root;
use super::super::input::TextInput;
use super::super::tab_stops::Stops;
use super::super::theme::{AMBER_400, RADIUS_XL, SURFACE, TwText, border, rgb};
use super::formats::{Contents, Format};
use super::json::{Document, Tree};
use super::json_pane::{JsonPane, Place};
use super::notebook::Notebook;
use super::notebook_pane::NotebookPane;
use super::text::scroll_by;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them.
const PANEL_FORMATS: [&str; 3] = ["json", "jsonl", "notebook"];

/// What a text is drawn as.
pub(super) struct View {
    drawn: AnyView,
    /// The field it has.
    field: Option<Entity<TextInput>>,
    /// What it scrolls by.
    scroll: ScrollHandle,
    /// The notebook it is, whose text is picked out with the mouse as that of a Markdown is, and what has the keys in the
    /// Viewer once that is pressed.
    notebook: Option<(Entity<NotebookPane>, FocusHandle)>,
}

impl View {
    pub(super) fn json(document: Document, place: Place, cx: &mut App) -> Self {
        let pane = cx.new(|cx| JsonPane::new(Tree::new(document), place, cx));
        Self::tree(&pane, cx)
    }

    fn tree(pane: &Entity<JsonPane>, cx: &App) -> Self {
        let tree = pane.read(cx);
        Self {
            field: Some(tree.search().clone()),
            scroll: tree.scroll().clone(),
            drawn: pane.clone().into(),
            notebook: None,
        }
    }

    pub(super) fn notebook(notebook: Notebook, place: Place, cx: &mut Context<Root>) -> Self {
        let root = cx.entity().downgrade();
        let pane = cx.new(|cx| NotebookPane::new(notebook, place, root, cx));
        Self::cells(&pane, cx)
    }

    fn cells(pane: &Entity<NotebookPane>, cx: &App) -> Self {
        let cells = pane.read(cx);
        Self {
            field: None,
            scroll: cells.scroll().clone(),
            drawn: pane.clone().into(),
            notebook: Some((pane.clone(), cells.focus().clone())),
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyView {
        self.drawn.clone()
    }

    pub(super) fn field(&self) -> Option<&Entity<TextInput>> {
        self.field.as_ref()
    }

    /// Whether the text of it pressed has the keys.
    pub(super) fn text_focused(&self, window: &Window) -> bool {
        self.notebook
            .as_ref()
            .is_some_and(|(_, focus)| focus.is_focused(window))
    }

    /// What is picked of its text, to be copied.
    pub(super) fn picked(&self, cx: &App) -> Option<String> {
        self.notebook.as_ref()?.0.read(cx).picked()
    }

    /// The keys that scroll a page in a browser scroll it, and, where its text is picked out, Ctrl+A (⌘A) picks all of
    /// that: whether `keystroke` was one of them. `focused`: the control that has the keys. Space presses the button it
    /// is on, and no link or code.
    pub(super) fn key(&self, keystroke: &Keystroke, focused: Option<&str>, cx: &mut App) -> bool {
        let modifiers = keystroke.modifiers;
        match (keystroke.key.as_str(), &self.notebook) {
            ("a", Some((notebook, _))) if modifiers.secondary(cx) && !modifiers.alt && !modifiers.shift => {
                notebook.update(cx, NotebookPane::pick_all);
                true
            }
            ("space", Some((notebook, _))) if !(modifiers.control || modifiers.alt || modifiers.platform) => {
                focused.is_none_or(|id| notebook.read(cx).is_text(id))
                    && scroll_by(&self.scroll, if modifiers.shift { "pageup" } else { "pagedown" })
            }
            (key, _) => !modifiers.modified() && scroll_by(&self.scroll, key),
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
    read: Option<Result<View, SharedString>>,
    /// The tree of that file drawn last, also while its text is no JSON: written in parts, or saved with a mistake.
    tree: Option<Entity<JsonPane>>,
    /// Its cells, as its tree.
    notebook: Option<Entity<NotebookPane>>,
}

impl PanelView {
    /// The panel, the parts of which that the keys come to are `stops` and which scrolls by `scroll`, has the text of the
    /// file at `path`, or none. The same as before is left as it is open, and so is as much as there is of it in the same
    /// file written since.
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
            self.tree = None;
            self.notebook = None;
        }
        self.read = match (format.read)(text.as_bytes().to_vec()) {
            Contents::Json(document) => {
                let tree = Tree::new(document);
                let pane = match self.tree.take() {
                    Some(pane) => {
                        pane.update(cx, |pane, cx| pane.read_again(tree, cx));
                        pane
                    }
                    None => {
                        let place = Place {
                            stops: stops.clone(),
                            within: Some(scroll.clone()),
                        };
                        cx.new(|cx| JsonPane::new(tree, place, cx))
                    }
                };
                let view = View::tree(&pane, cx);
                self.tree = Some(pane);
                Some(Ok(view))
            }
            Contents::Notebook(notebook) => {
                let view = if let Some(pane) = &self.notebook {
                    pane.update(cx, |pane, cx| pane.read_again(notebook, cx));
                    View::cells(pane, cx)
                } else {
                    let place = Place {
                        stops: stops.clone(),
                        within: Some(scroll.clone()),
                    };
                    View::notebook(notebook, place, cx)
                };
                self.notebook = view.notebook.as_ref().map(|(pane, _)| pane.clone());
                Some(Ok(view))
            }
            Contents::OnlyText { why, .. } => Some(Err(why.into())),
            _ => None,
        };
        self.of = Some((path.to_owned(), text.clone()));
    }

    pub(super) fn view(&self) -> Option<&View> {
        self.read.as_ref()?.as_ref().ok()
    }

    pub(in crate::ui) fn is_drawn(&self) -> bool {
        self.view().is_some()
    }

    /// What is picked of the text of what it is drawn as.
    pub(in crate::ui) fn picked_text(&self, cx: &App) -> Option<String> {
        self.view()?.picked(cx)
    }

    /// Lets go of what is picked of it.
    pub(in crate::ui) fn let_go(&self, cx: &mut App) {
        if let Some(notebook) = &self.notebook {
            notebook.update(cx, |notebook, cx| {
                if notebook.let_go() {
                    cx.notify();
                }
            });
        }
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

    /// Why it is shown only as a text.
    pub(in crate::ui) fn only_text(&self) -> Option<AnyElement> {
        let why = self.read.as_ref()?.as_ref().err()?;
        Some(only_text(why).into_any_element())
    }
}
