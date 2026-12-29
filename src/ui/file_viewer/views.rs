// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a JSON is as a tree and a Mermaid as a diagram: 「表示」 shows that and
//! 「テキスト」 the text, in the Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what draws
//! it, in [`View`].

use gasho_gpui::file_text::base_name;
use gasho_gpui::i18n;
use gpui::{AnyElement, AnyView, App, Context, Div, Entity, ScrollHandle, SharedString, div, prelude::*, px};

use super::super::Root;
use super::super::input::TextInput;
use super::super::tab_stops::Stops;
use super::super::theme::{AMBER_400, MUTED_FG, RADIUS_XL, RED_400, SURFACE, TwText, border, rgb};
use super::diagram::{Reading, Saved, read_apart};
use super::diagram_pane::DiagramPane;
use super::formats::{Contents, Format, Why};
use super::json::{Document, Tree};
use super::json_pane::{JsonPane, Place};
use super::mermaid;

/// The formats of `formats.rs` that the file panel reads too. It has the text already, of 1MB at most, and reads it in
/// the app: these take no longer than the text is long, and nothing in it crashes them. A Mermaid, which may do either,
/// is read by a process of its own there too.
const PANEL_FORMATS: [&str; 3] = ["json", "jsonl", mermaid::FORMAT];

/// What a text is drawn as.
pub(super) struct View {
    drawn: AnyView,
    /// The field it has.
    field: Option<Entity<TextInput>>,
    /// What it scrolls by; none of a diagram, which is moved.
    scroll: Option<ScrollHandle>,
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
            scroll: Some(tree.scroll().clone()),
            drawn: pane.clone().into(),
        }
    }

    pub(super) fn diagram(pane: &Entity<DiagramPane>) -> Self {
        Self {
            field: None,
            scroll: None,
            drawn: pane.clone().into(),
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyView {
        self.drawn.clone()
    }

    pub(super) fn field(&self) -> Option<&Entity<TextInput>> {
        self.field.as_ref()
    }

    pub(super) fn scroll(&self) -> Option<&ScrollHandle> {
        self.scroll.as_ref()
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
    read: Option<Result<View, Why>>,
    /// The tree of that file drawn last, also while its text is no JSON: written in parts, or saved with a mistake.
    tree: Option<Entity<JsonPane>>,
    /// The diagram of that file drawn last, as the tree.
    diagram: Option<Entity<DiagramPane>>,
    /// While it is read by a process of its own. What was read of the same file before is shown until then.
    reading: Option<Reading>,
    /// What came of saving a diagram while the panel shows the file at a path. The conversation may not be there to say
    /// it, and the diagram may be shown as its text by then, or be another.
    pub(super) saved: Option<(String, Saved)>,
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
            self.tree = None;
            self.diagram = None;
        }
        if format.id == mermaid::FORMAT {
            let place = Place {
                stops: stops.clone(),
                within: Some(scroll.clone()),
            };
            self.read_diagram(path, text, place, cx);
        } else {
            self.reading = None;
            self.read = match (format.read)(text.as_bytes().to_vec(), 0) {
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
                Contents::OnlyText { why, .. } => Some(Err(why)),
                _ => None,
            };
        }
        self.of = Some((path.to_owned(), text.clone()));
    }

    fn read_diagram(&mut self, path: &str, text: &SharedString, place: Place, cx: &Context<Root>) {
        if !self.of.as_ref().is_some_and(|(read_path, _)| read_path == path) || text.trim().is_empty() {
            self.read = None;
        }
        let name = SharedString::from(base_name(path).to_owned());
        self.reading = (!text.trim().is_empty()).then(|| {
            read_apart(text.clone(), cx, move |root, read, cx| {
                let view = &mut root.files.view;
                view.reading = None;
                view.read = Some(read.map(|drawing| {
                    let pane = match view.diagram.take() {
                        Some(pane) => {
                            pane.update(cx, |pane, cx| pane.read_again(drawing, cx));
                            pane
                        }
                        None => {
                            let root = cx.weak_entity();
                            cx.new(|cx| DiagramPane::new(drawing, name, root, place, cx))
                        }
                    };
                    let drawn = View::diagram(&pane);
                    view.diagram = Some(pane);
                    drawn
                }));
                cx.notify();
            })
        });
    }

    pub(super) fn view(&self) -> Option<&View> {
        self.read.as_ref()?.as_ref().ok()
    }

    pub(in crate::ui) fn is_drawn(&self) -> bool {
        self.view().is_some() || self.is_read_first()
    }

    /// Whether it is being read, and nothing was read of the file before.
    fn is_read_first(&self) -> bool {
        self.reading.is_some() && self.read.is_none()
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
        Some(only_text(&why.said().into()).into_any_element())
    }

    /// What came of saving a diagram, under the file at `path`.
    pub(in crate::ui) fn said(&self, path: &str) -> Option<AnyElement> {
        let (_, saved) = self.saved.as_ref().filter(|(of, _)| of == path)?;
        let said = outcome(saved).px_4().py_2().border_t_1().border_color(border());
        Some(said.into_any_element())
    }
}
