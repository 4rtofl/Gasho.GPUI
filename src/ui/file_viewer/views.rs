// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text that is also drawn as what it says, as a JSON is as a tree and a Mermaid as a diagram: 「表示」 shows that and
//! 「テキスト」 the text, in the Viewer and in the file panel. To add one: its format in [`PANEL_FORMATS`], and what draws
//! it, in [`View`].

use std::sync::Arc;

use gasho_gpui::file_text::base_name;
use gpui::{AnyElement, AnyView, App, Context, Div, Entity, SharedString, WeakEntity, div, prelude::*, px};

use super::super::Root;
use super::super::input::TextInput;
use super::super::theme::{AMBER_400, MUTED_FG, RADIUS_XL, SURFACE, TwText, border, rgb};
use super::diagram::{Drawing, Reading, read_apart};
use super::diagram_pane::DiagramPane;
use super::formats::{Contents, Format};
use super::json::{Document, Tree};
use super::json_pane::JsonPane;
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
}

impl View {
    pub(super) fn json(document: Document, cx: &mut App) -> Self {
        let pane = cx.new(|cx| JsonPane::new(Tree::new(document), cx));
        Self {
            field: Some(pane.read(cx).search().clone()),
            drawn: pane.into(),
        }
    }

    /// `large`: what opens it over the whole window, where it is not.
    pub(super) fn diagram(
        drawing: Arc<Drawing>,
        name: SharedString,
        large: Option<WeakEntity<Root>>,
        cx: &mut App,
    ) -> Self {
        Self {
            field: None,
            drawn: cx.new(|cx| DiagramPane::new(drawing, name, large, cx)).into(),
        }
    }

    /// It, in a column that it takes no more than the height of.
    pub(super) fn drawn(&self) -> AnyView {
        self.drawn.clone()
    }

    pub(super) fn field(&self) -> Option<&Entity<TextInput>> {
        self.field.as_ref()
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
    /// While it is read by a process of its own. What was read of the same file before is shown until then.
    reading: Option<Reading>,
}

impl PanelView {
    /// The panel has the text of the file at `path`, or none. The same as before is left as it is open.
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
        if format.id == mermaid::FORMAT {
            self.read_diagram(path, text, cx);
        } else {
            self.reading = None;
            self.read = match (format.read)(text.as_bytes().to_vec()) {
                Contents::Json(document) => Some(Ok(View::json(document, cx))),
                Contents::OnlyText { why, .. } => Some(Err(why.into())),
                _ => None,
            };
        }
        self.of = Some((path.to_owned(), text.clone()));
    }

    fn read_diagram(&mut self, path: &str, text: &SharedString, cx: &Context<Root>) {
        if !self.of.as_ref().is_some_and(|(read_path, _)| read_path == path) || text.trim().is_empty() {
            self.read = None;
        }
        let name = SharedString::from(base_name(path).to_owned());
        self.reading = (!text.trim().is_empty()).then(|| {
            read_apart(text.clone(), cx, move |root, read, cx| {
                let large = cx.entity().downgrade();
                let view = &mut root.files.view;
                view.read = Some(read.map(|drawing| View::diagram(drawing, name, Some(large), cx)));
                view.reading = None;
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
            let said = div().tw_text_sm().text_color(MUTED_FG()).child("図にしています…");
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
        Some(only_text(why).into_any_element())
    }
}
