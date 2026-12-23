// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Viewer: a file of any format open over the whole window, from the file panel, a file Claude sent or one the
//! person attached, as an image opens (`attached_image.rs`). It shows what is in the file where a format of
//! `formats.rs` reads it, and its kind and size otherwise, with the ways to save it and to open it by the app the OS
//! has for it.
//!
//! The file is read through gasho-hub's `/media/`: its size first, then its bytes when a format may read that many. The
//! bytes are read into what is shown by a process of its own (`reader.rs`). Closing the Viewer stops both.
//!
//! A text that is also drawn as what it says, as a JSON is as a tree, is drawn so in the file panel too (`views.rs`). A
//! Mermaid's diagram is also drawn in the texts that have one (`diagram_fence.rs`), and opens over the window from them.

mod diagram;
mod diagram_fence;
mod diagram_pane;
mod formats;
mod json;
mod json_pane;
mod local;
mod memory;
mod mermaid;
mod reader;
#[cfg(test)]
mod tests;
mod text;
mod views;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::attachment::remote_file_name;
use gasho_gpui::config::Device;
use gasho_gpui::file_text::{format_bytes, is_markdown};
use gasho_gpui::hub;
use gasho_gpui::image_view::is_previewed_image;
use gpui::{
    AnyElement, Context, Entity, FontWeight, Pixels, SharedString, Size, Task, Window, div, prelude::*, px, rgba,
};

use self::diagram::Drawing;
use self::diagram_fence::Fences;
use self::formats::{Contents, Format, MAX_TEXT, kind};
use self::text::TextPane;
use self::views::{View, only_text};
use super::anim::HoverColorsExt;
use super::dock_panel::panel_button;
use super::files_panel::view_options;
use super::input::TextInput;
use super::theme::{MUTED_FG, RADIUS_XL, RED_400, SURFACE, TwText, border, rgb};
use super::{Detail, Root, Screen, SidePanel, enter, icons::icon, tooltip};

pub(super) use self::diagram_fence::render as render_fence;
pub(super) use self::views::PanelView;

/// The largest file whose contents are read, whatever its format.
const MAX_BYTES: u64 = 50 * 1024 * 1024;
const TOO_LARGE: &str = "大きすぎるので、中身は表示しません。表示できるのは 50MB までです。";
const NOT_SHOWN: &str = "この形式の中身は表示できません。";

/// Reads a file and ends the process, when the app was started for that rather than to show its window (`reader.rs`).
pub(crate) fn read_if_asked() {
    reader::run_if_asked();
}

/// What the open session has of the Viewer.
#[derive(Default)]
pub(super) struct FileViewing {
    open: Option<FileViewer>,
    panel: Option<PanelFile>,
    /// The diagrams in its texts.
    fences: Fences,
}

/// The file opened last in the file panel.
struct PanelFile {
    /// Where it is in the session's folder.
    path: String,
    at: PanelFileAt,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelFileAt {
    /// The panel is reading it. The Viewer opens unless the panel can show it.
    Asked,
    /// The panel cannot show it, and gasho-hub is asked whether the Viewer can read it: an older gasho-daemon refuses.
    Checking,
    /// The Viewer can read it, and opens it again from the panel.
    Readable,
}

/// A file open over the whole window, or a diagram of a text or of the file panel.
struct FileViewer {
    /// Where the file is on the working server: a diagram opened by itself is none to save or to open elsewhere.
    path: Option<String>,
    name: String,
    /// Once gasho-hub has told it.
    size: Option<u64>,
    stage: Stage,
    /// Set as the Viewer closes, to stop what reads the file; it also tells this file from one opened after it.
    stop: Arc<AtomicBool>,
    /// It is being saved for another app to open.
    opening: bool,
    /// 「保存」 or 「別のアプリで開く」 was pressed: what came of it is shown.
    pressed: bool,
    _reading: Task<()>,
}

enum Stage {
    Reading,
    Text(Box<TextPane>),
    /// A text shown only as one, and why.
    OnlyText(SharedString, Box<TextPane>),
    /// A text drawn as what it says, and the text itself unless it is too large to be shown as one.
    Drawn(View, Option<Box<TextPane>>),
    /// Why what is in the file is not shown.
    Said(SharedString),
}

impl Stage {
    /// The text it shows: of one drawn as what it says, while the text is asked for (`source`).
    fn text(&self, source: bool) -> Option<&TextPane> {
        match self {
            Stage::Text(pane) | Stage::OnlyText(_, pane) => Some(pane),
            Stage::Drawn(_, pane) if source => pane.as_deref(),
            _ => None,
        }
    }

    /// What it shows a text drawn as.
    fn view(&self, source: bool) -> Option<&View> {
        match self {
            Stage::Drawn(view, pane) if !source || pane.is_none() => Some(view),
            _ => None,
        }
    }
}

impl Drop for FileViewer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl FileViewer {
    /// The file's kind and its size.
    fn facts(&self) -> String {
        match self.size {
            Some(size) => format!("{} · {}", kind(&self.name), format_bytes(size)),
            None => kind(&self.name),
        }
    }

    /// Whether another app may open it: not one it would run, nor one too large to be kept for that.
    fn opens_elsewhere(&self) -> bool {
        self.size.is_some_and(|size| size <= MAX_BYTES) && !local::is_program(&local::local_name(&self.name))
    }
}

/// The format that reads the file `name` of `size` bytes, or why what is in it is not shown.
fn format_for(name: &str, size: u64) -> Result<&'static Format, &'static str> {
    if size > MAX_BYTES {
        return Err(TOO_LARGE);
    }
    match Format::of(name) {
        Some(format) if size > format.max_bytes => Err(format.too_large),
        Some(format) => Ok(format),
        None => Err(NOT_SHOWN),
    }
}

/// A file on a working server, read through gasho-hub.
struct Remote {
    server: String,
    device: Device,
    machine: String,
    session_id: String,
    path: String,
}

impl Remote {
    fn size(&self) -> Result<u64, hub::Error> {
        hub::media_size(
            &hub::agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
        )
    }

    fn read(&self, max_bytes: u64, stop: &AtomicBool) -> Result<Vec<u8>, hub::Error> {
        hub::fetch_media_until(
            &hub::download_agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
            max_bytes as usize,
            stop,
        )
        .map(|media| media.bytes)
    }

    fn save(&self, to: &Path) -> Result<u64, hub::Error> {
        hub::download_media(
            &hub::download_agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
            to,
        )
    }
}

/// Whether a file is open in the Viewer.
pub(super) fn is_open(detail: &Detail) -> bool {
    detail.file_viewing.open.is_some()
}

/// Whether the text of the file open in the Viewer has the keys.
pub(super) fn text_focused(root: &Root, window: &Window) -> bool {
    root.detail_ref()
        .and_then(|detail| detail.file_viewing.open.as_ref()?.stage.text(root.files.source))
        .is_some_and(|pane| pane.is_focused(window))
}

/// The field of what a file is drawn as: in the Viewer, or in the file panel while nothing is open over the window.
pub(super) fn field(root: &Root) -> Option<&Entity<TextInput>> {
    let detail = root.detail_ref()?;
    let source = root.files.source;
    let view = match &detail.file_viewing.open {
        Some(viewer) => viewer.stage.view(source),
        None => root.files.view.view().filter(|_| {
            !source
                && !detail.viewing()
                && matches!(root.panel, SidePanel::File { .. })
                // Nor while the text is edited.
                && root.panel_file_input().is_none()
        }),
    };
    view?.field()
}

pub(super) fn close(detail: &mut Detail) {
    detail.file_viewing.open = None;
}

impl Root {
    /// The file at `path` of the open session, while its working server is connected.
    fn remote(&self, path: &str) -> Option<Remote> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, _) = live.open_session()?;
        let detail = live.detail.as_ref().filter(|_| machine.connected)?;
        Some(Remote {
            server: live.connected.server.clone(),
            device: live.connected.device.clone(),
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
            path: path.to_owned(),
        })
    }

    /// Opens the file at `path` on the working server, called `name`, over the whole window; `size`, when it is known.
    pub(super) fn open_file_viewer(&mut self, path: String, name: String, size: Option<u64>, cx: &mut Context<Self>) {
        let Some(remote) = self.remote(&path).map(Arc::new) else {
            return;
        };
        let stop = Arc::new(AtomicBool::new(false));
        let reading = Self::read_viewed_file(remote, size, stop.clone(), cx);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.stop_viewing();
        detail.file_viewing.open = Some(FileViewer {
            path: Some(path),
            name,
            size,
            stage: Stage::Reading,
            stop,
            opening: false,
            pressed: false,
            _reading: reading,
        });
        cx.notify();
    }

    /// Opens a diagram drawn elsewhere, called `name`, over the whole window.
    fn open_diagram(&mut self, drawing: Arc<Drawing>, name: SharedString, cx: &mut Context<Self>) {
        let text = Box::new(TextPane::new(&drawing.text, cx));
        let view = View::diagram(drawing, name.clone(), None, cx);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.stop_viewing();
        detail.file_viewing.open = Some(FileViewer {
            path: None,
            name: name.to_string(),
            size: None,
            stage: Stage::Drawn(view, Some(text)),
            stop: Arc::default(),
            opening: false,
            pressed: false,
            _reading: Task::ready(()),
        });
        // It is the diagram that was pressed, also where files were last shown as their text.
        self.set_file_source(false, cx);
        cx.notify();
    }

    fn read_viewed_file(
        remote: Arc<Remote>,
        size: Option<u64>,
        stop: Arc<AtomicBool>,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let size = match size {
                Some(size) => Ok(size),
                None => {
                    let remote = remote.clone();
                    cx.background_executor().spawn(async move { remote.size() }).await
                }
            };
            let Ok(Some(format)) = this.update(cx, |this, cx| this.viewed_file_sized(&stop, size, cx)) else {
                return;
            };
            let command = reader::command(format);
            let stopped = stop.clone();
            let read = cx
                .background_executor()
                .spawn(async move {
                    let bytes = remote
                        .read(format.max_bytes, &stopped)
                        .map_err(|error| error.to_string())?;
                    reader::read(command, bytes, reader::WITHIN, &stopped).map_err(|failure| failure.said().to_owned())
                })
                .await;
            this.update(cx, |this, cx| this.viewed_file_read(&stop, read, cx)).ok();
        })
    }

    /// The Viewer whose file `stop` stops the reading of, while it is open.
    fn file_viewer_of(&mut self, stop: &Arc<AtomicBool>) -> Option<&mut FileViewer> {
        self.detail_mut()?
            .file_viewing
            .open
            .as_mut()
            .filter(|viewer| Arc::ptr_eq(&viewer.stop, stop))
    }

    /// Shows the size gasho-hub told, or why it did not: the format that is to read the file.
    fn viewed_file_sized(
        &mut self,
        stop: &Arc<AtomicBool>,
        size: Result<u64, hub::Error>,
        cx: &mut Context<Self>,
    ) -> Option<&'static Format> {
        let viewer = self.file_viewer_of(stop)?;
        cx.notify();
        let size = match size {
            Ok(size) => size,
            Err(error) => {
                viewer.stage = Stage::Said(error.to_string().into());
                return None;
            }
        };
        viewer.size = Some(size);
        match format_for(&viewer.name, size) {
            Ok(format) => Some(format),
            Err(why) => {
                viewer.stage = Stage::Said(why.into());
                None
            }
        }
    }

    fn viewed_file_read(&mut self, stop: &Arc<AtomicBool>, read: Result<Contents, String>, cx: &mut Context<Self>) {
        let Some(viewer) = self.file_viewer_of(stop) else {
            return;
        };
        viewer.stage = match read {
            Ok(Contents::Text(text)) if text.is_empty() => Stage::Said("空のファイルです。".into()),
            Ok(Contents::Text(text)) => Stage::Text(Box::new(TextPane::new(&text, cx))),
            Ok(Contents::OnlyText { text, why }) => Stage::OnlyText(why.into(), Box::new(TextPane::new(&text, cx))),
            Ok(Contents::Json(document)) => {
                let text = document.text();
                let text = (text.len() <= MAX_TEXT).then(|| Box::new(TextPane::new(text, cx)));
                Stage::Drawn(View::json(document, cx), text)
            }
            Ok(Contents::Mermaid(diagram)) => {
                let text = Box::new(TextPane::new(&diagram.text, cx));
                let name = SharedString::from(viewer.name.clone());
                Stage::Drawn(View::diagram(Drawing::new(diagram), name, None, cx), Some(text))
            }
            Ok(Contents::Refused(why)) => Stage::Said(why.into()),
            Ok(Contents::Unknown) => Stage::Said(NOT_SHOWN.into()),
            Err(why) => Stage::Said(why.into()),
        };
        cx.notify();
    }

    fn viewed_text(&mut self) -> Option<&mut TextPane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Text(pane) | Stage::OnlyText(_, pane) => Some(pane.as_mut()),
            Stage::Drawn(_, pane) => pane.as_deref_mut(),
            _ => None,
        }
    }

    fn save_viewed_file(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.detail_mut().and_then(|detail| detail.file_viewing.open.as_mut()) else {
            return;
        };
        let Some(path) = viewer.path.clone() else {
            return;
        };
        viewer.pressed = true;
        let name = viewer.name.clone();
        self.save_file_as(path, name, cx);
    }

    /// Saves the file for the app the OS has for its format, and has that app open it; also once the Viewer is closed.
    fn open_viewed_file_elsewhere(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.detail_ref().and_then(|detail| detail.file_viewing.open.as_ref()) else {
            return;
        };
        if viewer.opening || !viewer.opens_elsewhere() {
            return;
        }
        let (name, stop) = (viewer.name.clone(), viewer.stop.clone());
        let Some(remote) = viewer.path.as_deref().and_then(|path| self.remote(path)) else {
            return;
        };
        let (machine, session_id) = (remote.machine.clone(), remote.session_id.clone());
        if let Some(detail) = self.detail_mut() {
            detail.error = None;
            detail.notice = None;
        }
        if let Some(viewer) = self.file_viewer_of(&stop) {
            viewer.opening = true;
            viewer.pressed = true;
        }
        cx.notify();
        let kept = cx
            .background_executor()
            .spawn(async move { local::keep(&name, |to| remote.save(to)) });
        cx.spawn(async move |this, cx| {
            let kept = kept.await;
            this.update(cx, |this, cx| {
                if let Some(viewer) = this.file_viewer_of(&stop) {
                    viewer.opening = false;
                }
                match kept {
                    Ok(file) => cx.open_with_system(&file),
                    Err(error) => {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript.is_for(&machine, &session_id)
                        {
                            detail.error = Some(format!("別のアプリで開けませんでした: {error}").into());
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The file at `path` of the session's folder is opened in the file panel, which is about to read it.
    pub(super) fn panel_file_asked(&mut self, path: &str) {
        if let Some(detail) = self.detail_mut() {
            detail.file_viewing.panel = Some(PanelFile {
                path: path.to_owned(),
                at: PanelFileAt::Asked,
            });
        }
    }

    /// The panel read the file at `path`, and has what is in it to show, or not (`shown`): the Viewer then opens it,
    /// where gasho-daemon lets it be read. An image is the panel's all the same, which says why it does not show it.
    pub(super) fn panel_file_read(&mut self, path: &str, shown: bool, cx: &mut Context<Self>) {
        if self.panel_file(path, PanelFileAt::Asked).is_none() {
            return;
        }
        let full = (!shown && !is_previewed_image(path))
            .then(|| self.in_session_folder(path))
            .flatten();
        let Some(remote) = full.and_then(|full| self.remote(&full)) else {
            // Read again, it opens nothing.
            self.forget_panel_file();
            return;
        };
        let Some(panel) = self.panel_file(path, PanelFileAt::Asked) else {
            return;
        };
        panel.at = PanelFileAt::Checking;
        let path = path.to_owned();
        let size = cx
            .background_executor()
            .spawn(async move { (remote.size(), remote.path) });
        cx.spawn(async move |this, cx| {
            let (size, full) = size.await;
            this.update(cx, |this, cx| {
                let Some(panel) = this.panel_file(&path, PanelFileAt::Checking) else {
                    return;
                };
                let Ok(size) = size else {
                    this.forget_panel_file();
                    return;
                };
                panel.at = PanelFileAt::Readable;
                // Not over what was opened meanwhile.
                if matches!(&this.panel, SidePanel::File { path: shown } if *shown == path)
                    && this.palette.is_none()
                    && this.menu.is_none()
                    && !this.modal_open()
                    && this.detail_ref().is_some_and(|detail| !detail.viewing())
                {
                    this.open_file_viewer(full, remote_file_name(&path).to_owned(), Some(size), cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Where the file at `path` of the open session's folder is on the working server.
    fn in_session_folder(&self, path: &str) -> Option<String> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (_, session) = live.open_session()?;
        Some(format!("{}/{path}", session.cwd.trim_end_matches('/')))
    }

    fn panel_file(&mut self, path: &str, at: PanelFileAt) -> Option<&mut PanelFile> {
        self.detail_mut()?
            .file_viewing
            .panel
            .as_mut()
            .filter(|panel| panel.path == path && panel.at == at)
    }

    fn forget_panel_file(&mut self) {
        if let Some(detail) = self.detail_mut() {
            detail.file_viewing.panel = None;
        }
    }
}

/// The way from the file panel, which cannot show the file at `path`, back to the Viewer, which was closed over it.
pub(super) fn panel_file_button(detail: &Detail, path: &str, cx: &Context<Root>) -> Option<AnyElement> {
    detail
        .file_viewing
        .panel
        .as_ref()
        .filter(|panel| panel.path == path && panel.at == PanelFileAt::Readable)?;
    let path = path.to_owned();
    Some(
        panel_button("panel-file-viewer", true)
            .debug_selector(|| "panel-file-viewer".into())
            .child(icon("maximize", 14., MUTED_FG()))
            .child("ビューアーで開く")
            .on_click(cx.listener(move |this, _, _, cx| {
                // The Viewer says why, when the file cannot be read any more.
                if let Some(full) = this.in_session_folder(&path) {
                    this.open_file_viewer(full, remote_file_name(&path).to_owned(), None, cx);
                }
            }))
            .into_any_element(),
    )
}

/// The Viewer over the whole window, as an image opens (`attached_image.rs`): the file's name and the close button above
/// the box of what is in it (70 % of the window high), and under it the file's kind and size, and what can be done with
/// it. `window`: the window's size, which the box and the margins follow.
pub(super) fn render(root: &Root, online: bool, window: Size<Pixels>, cx: &Context<Root>) -> Option<AnyElement> {
    let detail = root.detail_ref()?;
    let viewer = detail.file_viewing.open.as_ref()?;
    // gasho-web's `sm:`, from 640px on: wider margins.
    let wide = window.width >= px(640.);
    let shown = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .px(px(if wide { 12. } else { 8. }))
                .py(px(6.))
                .child(
                    div()
                        .id("file-viewer-title")
                        .when_some(viewer.path.clone(), |b, path| b.tooltip(tooltip::text_on_viewer(path)))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .px_1()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(SharedString::from(viewer.name.clone())),
                )
                .child(
                    div()
                        .id("file-viewer-close")
                        .debug_selector(|| "file-viewer-close".into())
                        .tooltip(tooltip::text_on_viewer("閉じる（Esc）"))
                        .size(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .cursor_pointer()
                        .hover_now(|b| b.bg(rgba(0xffffff1a)))
                        .child(icon("x", 20., rgba(0xffffffd9)))
                        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx))),
                ),
        )
        .child(
            div()
                .id("file-viewer-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(if wide { 16. } else { 8. }))
                .pb(px(if wide { 16. } else { 8. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(render_stage(root, detail, viewer, window, cx))
                        .child(render_info(root, detail, viewer, online, cx))
                        .children(render_outcome(detail, viewer)),
                ),
        );
    Some(
        enter::backdrop(
            "file-viewer-backdrop",
            div()
                .id("file-viewer")
                .debug_selector(|| "file-viewer".into())
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .flex_col()
                .text_color(rgba(0xffffffff))
                .child(enter::fade_in("file-viewer-enter", shown)),
            rgba(0x000000e6),
        )
        .into_any_element(),
    )
}

/// The box of what is in the file; without it, what is said in its place.
fn render_stage(
    root: &Root,
    detail: &Detail,
    viewer: &FileViewer,
    window: Size<Pixels>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let stage = div()
        .debug_selector(|| "file-viewer-stage".into())
        .flex_none()
        .w_full()
        .h(window.height * 0.7)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border());
    let source = root.files.source;
    if let Some(view) = viewer.stage.view(source) {
        return stage.bg(SURFACE()).child(view.drawn());
    }
    if let Some(pane) = viewer.stage.text(source) {
        let why = match &viewer.stage {
            Stage::OnlyText(why, _) => Some(only_text(why)),
            _ => None,
        };
        return stage
            .bg(SURFACE())
            .children(why.map(|why| why.px_3().py_2().border_b_1().border_color(border())))
            .child(pane.render(&viewer.name, &root.files, detail, cx));
    }
    let said = match &viewer.stage {
        Stage::Said(said) => said.clone(),
        _ => "読み込み中…".into(),
    };
    let selector = format!("file-viewer-said {said}");
    stage
        .items_center()
        .justify_center()
        .gap_3()
        .px(px(56.))
        .py_6()
        .text_center()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(icon("file-text", 40., MUTED_FG()))
        .child(div().debug_selector(move || selector).child(said))
}

/// Under the box: the file's kind and size, how its text is shown, 「別のアプリで開く」 and 「保存」.
fn render_info(
    root: &Root,
    detail: &Detail,
    viewer: &FileViewer,
    online: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    // Whether it has a text to be shown one way or another, and whether it is also drawn as what it says.
    let (text, drawn) = match &viewer.stage {
        Stage::Text(_) | Stage::OnlyText(..) => (true, is_markdown(&viewer.name)),
        Stage::Drawn(_, text) => (text.is_some(), true),
        Stage::Reading | Stage::Said(_) => (false, false),
    };
    let facts = viewer.path.is_some().then(|| {
        let facts = viewer.facts();
        let selector = format!("file-viewer-facts {facts}");
        div().debug_selector(move || selector).child(facts)
    });
    let can_open = online && !viewer.opening;
    let open = viewer.opens_elsewhere().then(|| {
        panel_button("file-viewer-open-elsewhere", can_open)
            .debug_selector(|| "file-viewer-open-elsewhere".into())
            .tooltip(tooltip::text_on_viewer(
                "この端末に読み取り専用で保存して、OS が決めているアプリで開く",
            ))
            .child(icon("external-link", 14., MUTED_FG()))
            .child(if viewer.opening {
                "開いています…"
            } else {
                "別のアプリで開く"
            })
            .when(can_open, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.open_viewed_file_elsewhere(cx)))
            })
    });
    let saving = detail.saving_file.is_some();
    let can_save = online && !saving;
    let save = viewer.path.is_some().then(|| {
        panel_button("file-viewer-save", can_save)
            .debug_selector(|| "file-viewer-save".into())
            .tooltip(tooltip::text_on_viewer("この端末に保存する"))
            .child(icon("download", 14., MUTED_FG()))
            .child(if saving { "保存中…" } else { "保存" })
            .when(can_save, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.save_viewed_file(cx)))
            })
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .tw_text_xs()
        .tabular_nums()
        .text_color(MUTED_FG())
        .children(facts)
        // It goes to the right by itself, and the buttons with it.
        .when(text, |b| b.child(view_options(&root.files, drawn, cx)))
        .child(
            div()
                .when(!text, |b| b.ml_auto())
                .flex()
                .items_center()
                .gap(px(6.))
                .children(open)
                .children(save),
        )
}

/// What came of 「保存」 or 「別のアプリで開く」, which the conversation says under the Viewer.
fn render_outcome(detail: &Detail, viewer: &FileViewer) -> Option<impl IntoElement + use<>> {
    let (said, color) = match (&detail.error, &detail.notice) {
        _ if !viewer.pressed => return None,
        (Some(error), _) => (error.clone(), rgb(RED_400)),
        (None, Some(notice)) => (notice.clone(), rgba(0xffffffd9)),
        (None, None) => return None,
    };
    let selector = format!("file-viewer-outcome {said}");
    Some(
        div()
            .debug_selector(move || selector)
            .tw_text_xs()
            .text_color(color)
            .child(said),
    )
}
