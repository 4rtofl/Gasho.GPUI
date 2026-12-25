// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The files of an archive in the Viewer, in their folders: a folder pressed is folded or unfolded, and a file pressed
//! opens over the list (`inner.rs`), or is saved by its button.

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

use gasho_gpui::file_text::format_bytes;
use gasho_gpui::image_view::is_attached_image;
use gpui::{AnyElement, ClickEvent, Context, Keystroke, ScrollHandle, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::dock_panel::panel_button;
use super::super::focus_ring::FocusRingExt as _;
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, Stops, act};
use super::super::theme::{MUTED_FG, SKY_400, SURFACE_RAISED, TwText, border, rgb};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, tooltip};
use super::archive::{Listing, Row};
use super::formats::Format;
use super::inner::InnerFile;
use super::text::scroll_by;
use super::{FileViewer, SAVING_ANOTHER, Stage};

/// How high a row is, a folder's and a file's: the button to save a file, 26px high, does not make its row higher.
const ROW_HEIGHT: f32 = 37.;
/// How far a row is from the one of the folder it is in, up to the depth where its name would have no room left: in a
/// window from 640px wide on, and in a narrower one.
const STEP: f32 = 18.;
const DEEPEST: usize = 12;
const DEEPEST_NARROW: usize = 5;

/// What the ids of a row and of its button begin with among the controls of the Viewer, before the number of the row.
const ROW: &str = "archive-row-";
const SAVE: &str = "archive-save-";

pub(super) struct ArchivePane {
    /// The archive the files are taken out of, and its format.
    format: &'static Format,
    bytes: Arc<Vec<u8>>,
    listing: Listing,
    /// The folders folded, by the number of their row.
    folded: HashSet<usize>,
    /// The rows in no folded folder.
    shown: Vec<usize>,
    /// The row whose file was opened last.
    opened: Option<usize>,
    /// A click began on the list: until then it is the second of a double click on what the list took the place of.
    clicked: bool,
    pub(super) scroll: ScrollHandle,
}

impl ArchivePane {
    pub(super) fn new(format: &'static Format, bytes: Arc<Vec<u8>>, listing: Listing) -> Self {
        Self {
            format,
            bytes,
            folded: HashSet::new(),
            shown: (0..listing.rows.len()).collect(),
            listing,
            opened: None,
            clicked: false,
            scroll: ScrollHandle::new(),
        }
    }

    /// How many files there are, and how large they are once taken out.
    pub(super) fn facts(&self) -> String {
        format!(
            "ファイル {} 件 · 展開すると {}",
            self.listing.files,
            format_bytes(self.listing.size)
        )
    }

    /// The control the file opened last was opened by, which has the keys again as the file closes.
    pub(super) fn opener(&self) -> Option<SharedString> {
        self.opened.map(|at| format!("{ROW}{at}").into())
    }

    fn fold(&mut self, folder: usize) {
        if !self.folded.remove(&folder) {
            self.folded.insert(folder);
        }
        self.shown = shown(&self.listing.rows, &self.folded);
    }

    /// Where the row `at` is in the archive: `images/shot.png`.
    fn path(&self, at: usize) -> String {
        let mut names = vec![self.listing.rows[at].name.as_str()];
        let mut depth = self.listing.rows[at].depth;
        for row in self.listing.rows[..at].iter().rev() {
            if depth == 0 {
                break;
            }
            // Among the rows before it, the last one less deep is the folder it is in.
            if row.depth < depth {
                names.push(&row.name);
                depth = row.depth;
            }
        }
        names.reverse();
        names.join("/")
    }

    /// `wide`: there is room for when each was changed.
    pub(super) fn render(&self, wide: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let rows = lazy_rows(
            self.shown.len(),
            cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                let Some(detail) = root.detail_ref() else {
                    return Vec::new();
                };
                archive_of(detail)
                    .map(|pane| pane.rows(rows, wide, detail, cx))
                    .unwrap_or_default()
            }),
        )
        .focused_from(move |window, cx| focused_row(view.read(cx).detail_ref()?, window));
        let cut = self.listing.cut.then(|| {
            format!(
                "ファイルが多いので、{} 行めまで表示しています。",
                self.listing.rows.len()
            )
        });
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("file-viewer-archive")
                    .debug_selector(|| "file-viewer-archive".into())
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .child(rows)
                    .scrollbars()
                    .handle(&self.scroll),
            )
            .children(cut.map(|cut| {
                div()
                    .flex_none()
                    .px_3()
                    .py_2()
                    .border_t_1()
                    .border_color(border())
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(cut)
            }))
    }

    fn rows(&self, rows: Range<usize>, wide: bool, detail: &Detail, cx: &Context<Root>) -> Vec<AnyElement> {
        let archive = detail.file_viewing.open.as_ref().map_or("", |viewer| &viewer.path);
        // One file is saved at a time.
        let saving = (detail.saving_file.as_ref())
            .map(|(_, path)| path.strip_prefix(archive).and_then(|path| path.strip_prefix('/')));
        rows.filter_map(|i| self.shown.get(i))
            .map(|&at| self.row(at, wide, saving, &detail.viewer_stops, cx))
            .collect()
    }

    /// `saving`: where in the archive the file being saved is, or none when it is another's.
    fn row(
        &self,
        at: usize,
        wide: bool,
        saving: Option<Option<&str>>,
        stops: &Stops,
        cx: &Context<Root>,
    ) -> AnyElement {
        let row = &self.listing.rows[at];
        let stop = stops.stop_in(format!("{ROW}{at}"), &self.scroll, cx);
        let folded = self.folded.contains(&at);
        let (mark, color) = match row.file {
            None if folded => ("folder", rgb(SKY_400)),
            None => ("folder-open", rgb(SKY_400)),
            Some(_) if is_attached_image(&row.name) => ("file-image", MUTED_FG()),
            Some(_) => ("file-text", MUTED_FG()),
        };
        let chevron = row
            .file
            .is_none()
            .then(|| icon(if folded { "chevron-right" } else { "chevron-down" }, 14., MUTED_FG()));
        let save = row.file.map(|_| {
            let (name, saved) = (row.name.clone(), row.name.clone());
            let saving_it = (saving.flatten()).is_some_and(|path| path.ends_with(&row.name) && path == self.path(at));
            let button = panel_button(("file-viewer-entry-save", at), saving.is_none())
                .debug_selector(move || format!("file-viewer-entry-save {name}"))
                .tooltip(tooltip::text_on_viewer(if saving.is_some() && !saving_it {
                    SAVING_ANOTHER
                } else {
                    "この端末に保存する"
                }))
                .child(if saving_it {
                    div()
                        .debug_selector(move || format!("file-viewer-entry-saving {saved}"))
                        .child("保存中…")
                } else {
                    div().child("保存")
                });
            let stop = stops.stop_in(format!("{SAVE}{at}"), &self.scroll, cx);
            let button = button
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    // Its row would open it, also while another file is saved.
                    cx.stop_propagation();
                    if this.clicked_archive(event) {
                        this.focus_archived(format!("{SAVE}{at}"), window, cx);
                        this.save_archived_file(at, cx);
                    }
                }))
                .focus_ring(Some(&stop.focus))
                .button_outline();
            // As high as the row, which comes into view with the button.
            div()
                .relative()
                .h_full()
                .flex()
                .items_center()
                .child(button)
                .child(stop.holder(BUTTON_KEYS, act(cx, move |this, _, cx| this.save_archived_file(at, cx))))
        });
        let deepest = if wide { DEEPEST } else { DEEPEST_NARROW };
        let (name, called) = (row.name.clone(), row.name.clone());
        div()
            .id(("file-viewer-entry", at))
            .debug_selector(move || format!("file-viewer-entry {name}"))
            .relative()
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap_2()
            .pl(px(12. + STEP * row.depth.min(deepest) as f32))
            .pr_3()
            .border_b_1()
            .border_color(border())
            .cursor_pointer()
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            // Before its button, as Tab goes through them.
            .child(stop.holder(
                BUTTON_KEYS,
                act(cx, move |this, window, cx| this.press_archived(at, window, cx)),
            ))
            .child(div().flex_none().w(px(14.)).children(chevron))
            .child(icon(mark, 16., color))
            .child(
                div()
                    .id(("file-viewer-entry-name", at))
                    .debug_selector(move || format!("file-viewer-entry-name {called}"))
                    .tooltip(tooltip::text_on_viewer(row.name.clone()))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .tw_text_sm()
                    .child(row.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .gap_3()
                    .tw_text_xs()
                    .tabular_nums()
                    .text_color(MUTED_FG())
                    .children(row.file.map(|file| format_bytes(file.size)))
                    .children(row.modified.clone().filter(|_| wide).map(|modified| {
                        // The sizes before it end in one column.
                        div().w(px(144.)).whitespace_nowrap().text_right().child(modified)
                    })),
            )
            .child(
                div()
                    .flex_none()
                    // Wider for 「保存中…」 alone.
                    .min_w(px(52.))
                    .h_full()
                    .flex()
                    .justify_end()
                    .children(save),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if this.clicked_archive(event) {
                    this.press_archived(at, window, cx);
                }
            }))
            .focus_ring(Some(&stop.focus))
            // The rows are as wide as the box that cuts them.
            .inset()
            .into_any_element()
    }
}

/// The archive open in the Viewer.
fn archive_of(detail: &Detail) -> Option<&ArchivePane> {
    match &detail.file_viewing.open {
        Some(FileViewer {
            stage: Stage::Archive(pane),
            ..
        }) => Some(pane),
        _ => None,
    }
}

/// The place, among the rows shown, of the one that has the focus or whose button has it.
fn focused_row(detail: &Detail, window: &Window) -> Option<usize> {
    let at = row_of(&detail.viewer_stops.focused_id(window)?)?;
    archive_of(detail)?.shown.binary_search(&at).ok()
}

/// The row that the control `id` of the Viewer is, or is the button of.
fn row_of(id: &str) -> Option<usize> {
    let at = id.strip_prefix(ROW).or_else(|| id.strip_prefix(SAVE))?;
    at.parse().ok()
}

/// The rows in no folder of `folded`.
fn shown(rows: &[Row], folded: &HashSet<usize>) -> Vec<usize> {
    // How deep the folded folder is that the rows are in, while they are in one.
    let mut within = None;
    let mut shown = Vec::new();
    for (at, row) in rows.iter().enumerate() {
        if within.is_some_and(|depth| row.depth > depth) {
            continue;
        }
        within = folded.contains(&at).then_some(row.depth);
        shown.push(at);
    }
    shown
}

impl Root {
    /// The keys that scroll a page in a browser scroll the list, whatever of the Viewer has the focus, but not under an
    /// image of it: whether `keystroke` was one of them. Space presses the button it is on.
    pub(in crate::ui) fn viewed_archive_key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let taken = !keystroke.modifiers.modified()
            && self.detail_ref().is_some_and(|detail| {
                detail.file_viewing.image.is_none()
                    && archive_of(detail).is_some_and(|pane| scroll_by(&pane.scroll, &keystroke.key))
            });
        if taken {
            cx.notify();
        }
        taken
    }

    /// The file at the row `at` of the archive in the Viewer: what takes it out, where it is, its name and its size.
    fn archived_file(&mut self, at: usize) -> Option<(InnerFile, String, String, u64)> {
        let archive = self.detail_ref()?.file_viewing.open.as_ref()?.path.clone();
        let pane = self.viewed_archive()?;
        let row = pane.listing.rows.get(at)?;
        let file = row.file?;
        let inner = InnerFile {
            format: pane.format,
            bytes: pane.bytes.clone(),
            part: file.part,
        };
        Some((
            inner,
            format!("{archive}/{}", pane.path(at)),
            row.name.clone(),
            file.size,
        ))
    }

    /// Whether a click is one on the list: not when it is the second of a double click on an archive that the list has
    /// taken the place of since.
    fn clicked_archive(&mut self, event: &ClickEvent) -> bool {
        self.viewed_archive().is_some_and(|pane| {
            pane.clicked |= event.click_count() < 2;
            pane.clicked
        })
    }

    /// The row `at` is pressed: a file opens, and a folder is folded or unfolded.
    fn press_archived(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((file, path, name, size)) = self.archived_file(at) {
            if let Some(pane) = self.viewed_archive() {
                pane.opened = Some(at);
            }
            self.open_inner_file(file, path, name, size, cx);
            // The row goes with the list: the keys come to the first button, as when the Viewer opens.
            if let Some(detail) = self.detail_ref() {
                window.focus(&detail.viewer_stops.get("close", cx), cx);
            }
        } else if let Some(pane) = self.viewed_archive() {
            pane.fold(at);
            self.focus_archived(format!("{ROW}{at}"), window, cx);
            cx.notify();
        }
    }

    /// The control `id` of the list was pressed: it has the keys from then, which the mouse alone would leave where they
    /// were, on 「閉じる」 or on a row that is no longer shown.
    fn focus_archived(&self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_ref() {
            window.focus(&detail.viewer_stops.get(id, cx), cx);
        }
    }

    fn save_archived_file(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.detail_ref().is_none_or(|detail| detail.saving_file.is_some()) {
            return;
        }
        let Some((file, path, name, _)) = self.archived_file(at) else {
            return;
        };
        self.viewed_file_pressed();
        self.save_inner_file(&file, path, &name, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folded_folder_hides_what_it_holds_and_no_more() {
        let rows: Vec<Row> = [("a", 0), ("b", 1), ("1", 2), ("2", 1), ("c", 0), ("3", 1), ("4", 0)]
            .map(|(name, depth)| Row {
                name: name.into(),
                depth,
                modified: None,
                file: None,
            })
            .into();
        let names = |folded: &[usize]| {
            shown(&rows, &folded.iter().copied().collect())
                .into_iter()
                .map(|at| rows[at].name.as_str())
                .collect::<String>()
        };
        assert_eq!(names(&[]), "ab12c34");
        assert_eq!(names(&[1]), "ab2c34");
        assert_eq!(names(&[0]), "ac34");
        // `b`, folded, stays so in `a`, folded too.
        assert_eq!(names(&[0, 1, 4]), "ac4");
    }
}
