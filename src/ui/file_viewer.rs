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
mod excel;
mod formats;
mod grid;
mod json;
mod json_pane;
mod local;
mod memory;
mod mermaid;
mod reader;
mod sheets;
mod table;
#[cfg(test)]
mod tests;
mod text;
mod views;

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::attachment::remote_file_name;
use gasho_gpui::config::Device;
use gasho_gpui::file_text::{format_bytes, is_markdown};
use gasho_gpui::http::block_on;
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::image_view::is_previewed_image;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, KeyDownEvent, Keystroke, MouseDownEvent,
    MouseUpEvent, Pixels, Rgba, SharedString, Size, Task, Window, canvas, div, prelude::*, px, rgba,
};

use self::diagram::Drawing;
use self::diagram_fence::Fences;
use self::diagram_pane::DiagramPane;
use self::formats::{Contents, Format, LARGE_TEXT, MAX_TEXT, is_text_name, kind};
use self::grid::TablePane;
use self::json_pane::Place;
use self::sheets::SheetsPane;
use self::text::{TextPane, draws_markdown, scroll_by};
use self::views::{View, only_text};
use super::anim::HoverColorsExt;
use super::dock_panel::panel_button;
use super::files_panel::{Files, view_options_on_viewer};
use super::focus_ring::{Acts, acted, button_pressed, kept_down, watch_pointer};
use super::input::TextInput;
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{Stop, Stops, act};
use super::theme::{FOREGROUND, MUTED_FG, RADIUS_XL, SURFACE, TwText, border};
use super::touch::ScrollsDown as _;
use super::{Detail, Popover, Root, Screen, SidePanel, enter, icons::icon, rich_text, tooltip, trial, window_controls};

pub(super) use self::diagram_fence::{
    had_keys as fence_had_keys, hold as hold_fences, hold_box as hold_boxed_fences, panel_drawn,
    render as render_fence, saved as diagram_saved,
};
pub(super) use self::views::PanelView;

/// The largest file whose contents are read, whatever its format.
const MAX_BYTES: u64 = 50 * 1024 * 1024;
/// The ids of what is said of a larger one, and of one no format reads.
const TOO_LARGE: &str = "viewer-too-large";
const NOT_SHOWN: &str = "viewer-not-shown";
/// The id of the table shown among the stops of the Viewer.
const TABLE: &str = "table";
/// The text of the cell picked in it.
const PICKED: &str = "picked";

/// Reads a file and ends the process, when the app was started for that rather than to show its window (`reader.rs`).
pub(crate) fn read_if_asked() {
    reader::run_if_asked();
}

/// Takes away the files saved before for other apps to open and no longer used, while the app starts.
pub(crate) fn clear_unused_files() {
    std::thread::spawn(local::clear_unused);
}

/// Hears what the pointer does wherever in the window of `root`, before anything drawn takes it: the panel over the
/// conversation and the Viewer keep the mouse from the element of the window that hears it
/// ([`super::focus_ring::watch_input`]).
pub(super) fn watch_buttons(root: &Entity<Root>) -> AnyElement {
    let root = root.downgrade();
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase.capture() {
                    root.update(cx, |root, cx| root.button_around_viewer(event, window, cx))
                        .ok();
                }
            });
            // Files of another app are dropped with no button pressed here.
            window.on_mouse_event(|_: &MouseUpEvent, phase, _, cx| {
                if phase.capture() && cx.has_active_drag() {
                    acted(cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
    .into_any_element()
}

/// What the open session has of the Viewer.
#[derive(Default)]
pub(super) struct FileViewing {
    open: Option<FileViewer>,
    panel: Option<PanelFile>,
    /// The diagrams in its texts.
    fences: Fences,
    /// What had the keys in the file shown again as a diagram of its text closed ([`back`]), until it has them again.
    back_to: Option<FocusHandle>,
    /// How much the person had done ([`Acts`]) as the file panel was asked for its file.
    asked_after: usize,
    /// The Viewer that was open, if one was, as the last press of a key or the mouse began: its `stop`.
    at_press: Option<Arc<AtomicBool>>,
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
    /// The Viewer then opens (`opens`), but not for a file the panel went back to.
    Checking { opens: bool },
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
    /// What came of 「別のアプリで開く」 and of 「保存」, the last time each was pressed for this file, or of saving a
    /// diagram. The conversation says it as well, but one thing at a time, of any file and of whatever else it has to say.
    opened: Option<Outcome>,
    saved: Option<Outcome>,
    /// Whether a diagram opened by itself is shown as its text; a file is as the file panel shows one.
    source: Option<bool>,
    /// The file whose text the diagram was opened from, shown again as it closes.
    under: Option<Box<Under>>,
    _reading: Task<()>,
}

/// A file open in the Viewer under a diagram of its text, with the parts the keys come to there and what had them before
/// it opened.
struct Under {
    viewer: FileViewer,
    stops: Stops,
    opener: Option<FocusHandle>,
}

/// What the press of a button came to, or why it failed, in words.
type Outcome = Result<SharedString, SharedString>;

enum Stage {
    Reading,
    Text(Box<TextPane>),
    /// A text shown only as one, and why.
    OnlyText(SharedString, Box<TextPane>),
    /// A text drawn as what it says, and the text itself unless it is too large to be shown as one.
    Drawn(View, Option<Box<TextPane>>),
    Sheets(Box<SheetsPane>),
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
    /// Whether what is also drawn as what it says is shown as its text.
    fn source(&self, files: &Files) -> bool {
        self.source.unwrap_or(files.source)
    }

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

/// Whether there is nothing to see in `text`, of the file `name`, as the file panel says of it too.
fn nothing_in(name: &str, text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.is_empty() || is_markdown(name) && text.trim().is_empty()
}

/// The format that reads the file `name` of `size` bytes, or the id of why what is in it is not shown.
fn format_for(name: &str, size: u64) -> Result<&'static Format, &'static str> {
    match Format::of(name) {
        Some(format) if size <= format.max_bytes.min(MAX_BYTES) => Ok(format),
        Some(format) => Err(too_large(format, name, size)),
        None if size > MAX_BYTES => Err(TOO_LARGE),
        None => Err(NOT_SHOWN),
    }
}

/// The id of what is said of the file `name` of `size` bytes, which is more than `format` reads.
fn too_large(format: &Format, name: &str, size: u64) -> &'static str {
    // A text's is what is tried of any file no other format takes.
    match format.id {
        "text" if is_text_name(name) => LARGE_TEXT,
        "text" if size > MAX_BYTES => TOO_LARGE,
        _ => format.too_large,
    }
}

/// A file on a working server, read through gasho-hub, on the thread that asks: not the window's.
struct Remote {
    server: String,
    device: Device,
    machine: String,
    session_id: String,
    path: String,
}

impl Remote {
    fn size(&self) -> Result<u64, hub::Error> {
        // It waits for longer than gasho-hub does for the working server (15 seconds), which then says so.
        block_on(hub::media_size(
            &hub::download_agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
        ))
    }

    fn read(&self, max_bytes: u64, stop: &AtomicBool) -> Result<Vec<u8>, hub::Error> {
        block_on(hub::fetch_media_until(
            &hub::download_agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
            max_bytes as usize,
            stop,
        ))
        .map(|media| media.bytes)
    }

    fn save(&self, to: &Path) -> Result<u64, hub::Error> {
        block_on(hub::download_media(
            &hub::download_agent(),
            &self.server,
            &self.device,
            &self.machine,
            &self.session_id,
            &self.path,
            to,
        ))
    }
}

/// How much the person has done in the window ([`Acts`]).
fn acts(cx: &App) -> usize {
    cx.try_global::<Acts>().map_or(0, |acts| acts.0)
}

/// Whether a file is open in the Viewer.
pub(super) fn is_open(detail: &Detail) -> bool {
    detail.file_viewing.open.is_some()
}

/// Whether the text of the file open in the Viewer has the keys.
pub(super) fn text_focused(root: &Root, window: &Window) -> bool {
    root.detail_ref()
        .and_then(|detail| detail.file_viewing.open.as_ref())
        .and_then(|viewer| viewer.stage.text(viewer.source(&root.files)))
        .is_some_and(|pane| pane.is_focused(window))
}

/// The field of what a file is drawn as: in the Viewer, or in the file panel while nothing is open over the window.
pub(super) fn field(root: &Root) -> Option<&Entity<TextInput>> {
    let detail = root.detail_ref()?;
    let view = match &detail.file_viewing.open {
        Some(viewer) => viewer.stage.view(viewer.source(&root.files)),
        None => root.files.view.view().filter(|_| {
            !root.files.source
                && !detail.viewing()
                && matches!(root.panel, SidePanel::File { .. })
                // Nor while the text is edited.
                && root.panel_file_input().is_none()
        }),
    };
    view?.field()
}

/// What is picked of the text of the file open in the Viewer, or the text of the cell picked of its table.
pub(super) fn picked_text(root: &Root) -> Option<String> {
    let viewer = root.detail_ref()?.file_viewing.open.as_ref()?;
    if let Stage::Sheets(pane) = &viewer.stage {
        // An empty cell leaves what was copied before.
        return Some(pane.table()?.picked_text().to_owned()).filter(|text| !text.is_empty());
    }
    let pane = viewer.stage.text(viewer.source(&root.files))?;
    pane.picked(draws_markdown(&viewer.name, &root.files), root.files.wrap)
}

pub(super) fn close(detail: &mut Detail) {
    let under = (detail.file_viewing.open.take()).and_then(|mut viewer| viewer.under.take());
    if let Some(under) = under {
        detail.viewer_opener = under.opener;
    }
}

/// Closes a diagram opened from the text of a file open in the Viewer, which is shown again: whether it was one.
pub(super) fn back(detail: &mut Detail) -> bool {
    let open = &mut detail.file_viewing.open;
    let Some(under) = open.as_mut().and_then(|viewer| viewer.under.take()) else {
        return false;
    };
    *open = Some(under.viewer);
    detail.viewer_stops = under.stops;
    detail.file_viewing.back_to = std::mem::replace(&mut detail.viewer_opener, under.opener);
    detail.viewing_now = Rc::default();
    true
}

/// What the keys go back to in the file shown again ([`back`]).
pub(super) fn back_to(detail: &mut Detail) -> Option<FocusHandle> {
    detail.file_viewing.back_to.take()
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
    /// While the working server is offline, the Viewer says so.
    pub(super) fn open_file_viewer(&mut self, path: String, name: String, size: Option<u64>, cx: &mut Context<Self>) {
        let stop = Arc::new(AtomicBool::new(false));
        let (stage, reading) = match self.remote(&path) {
            Some(remote) => (
                Stage::Reading,
                Self::read_viewed_file(Arc::new(remote), size, stop.clone(), cx),
            ),
            None => (Stage::Said(i18n::text("viewer-offline").into()), Task::ready(())),
        };
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.stop_viewing();
        // Where the code of a Markdown is scrolled to is kept with them, by its place in the text alone.
        detail.viewer_stops = Stops::default();
        detail.file_viewing.open = Some(FileViewer {
            path: Some(path),
            name,
            size,
            stage,
            stop,
            opening: false,
            opened: None,
            saved: None,
            source: None,
            under: None,
            _reading: reading,
        });
        self.close_over_viewer(cx);
    }

    /// The Viewer opens: what is drawn over it closes. The sidebar of a narrow window, the usage details, the bubble, and
    /// the card of a number, open or about to be.
    fn close_over_viewer(&mut self, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.close_popover(cx);
        self.close_bubble(cx);
        rich_text::close_card(cx);
        tooltip::cover(true, cx);
        cx.notify();
    }

    /// Opens a diagram drawn elsewhere, called `name`, over the whole window: also over the file open in the Viewer, whose
    /// text it is in.
    fn open_diagram(&mut self, drawing: Arc<Drawing>, name: SharedString, cx: &mut Context<Self>) {
        let text = Box::new(TextPane::new(&drawing.text, cx));
        let stops = Stops::default();
        let view = Self::viewed_diagram(drawing, name.clone(), stops.clone(), cx);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let under = detail.file_viewing.open.take().map(|viewer| {
            Box::new(Under {
                viewer,
                stops: detail.viewer_stops.clone(),
                // The keys go to the diagram's controls as to those of any file that opens.
                opener: detail.viewer_opener.take(),
            })
        });
        detail.stop_viewing();
        detail.viewer_stops = stops;
        detail.file_viewing.open = Some(FileViewer {
            path: None,
            name: name.to_string(),
            size: None,
            stage: Stage::Drawn(view, Some(text)),
            stop: Arc::default(),
            opening: false,
            opened: None,
            saved: None,
            // It is the diagram that was pressed, also where files are shown as their text.
            source: Some(false),
            under,
            _reading: Task::ready(()),
        });
        self.close_over_viewer(cx);
    }

    /// `drawing`, drawn in the Viewer, whose parts the keys come to are `stops`.
    fn viewed_diagram(drawing: Arc<Drawing>, name: SharedString, stops: Stops, cx: &mut Context<Self>) -> View {
        let root = cx.weak_entity();
        let place = Place { stops, within: None };
        View::diagram(&cx.new(|cx| DiagramPane::new(drawing, name, root, place, cx)))
    }

    /// Shows what the Viewer has as its text (`source`) or as what it says: a file's is as the file panel shows it too.
    pub(super) fn set_viewed_source(&mut self, source: bool, cx: &mut Context<Self>) {
        let viewer = (self.detail_mut()).and_then(|detail| detail.file_viewing.open.as_mut());
        if let Some(shown) = viewer.and_then(|viewer| viewer.source.as_mut()) {
            *shown = source;
            cx.notify();
        } else {
            self.set_file_source(source, cx);
        }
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
            let command = reader::command(format, 0);
            let stopped = stop.clone();
            let read = cx
                .background_executor()
                .spawn(async move {
                    let bytes = remote
                        .read(format.max_bytes, &stopped)
                        .map_err(|error| error.to_string())?;
                    let bytes = Arc::new(bytes);
                    // A Mermaid's text is there to be shown whatever comes of drawing it.
                    let is_mermaid = format.id == mermaid::FORMAT;
                    reader::read(command, bytes.clone(), reader::WITHIN, &stopped)
                        .or_else(|failure| {
                            let text = is_mermaid.then(|| formats::text(bytes.to_vec()));
                            match text {
                                Some(Contents::Text(text)) => Ok(Contents::OnlyText {
                                    text,
                                    why: diagram::not_drawn(&failure),
                                }),
                                _ => Err(failure.said().into_owned()),
                            }
                        })
                        .map(|contents| (contents, bytes))
                })
                .await;
            this.update(cx, |this, cx| this.viewed_file_read(&stop, format, read, cx))
                .ok();
        })
    }

    /// The Viewer whose file `stop` stops the reading of, while it is open.
    fn file_viewer_of(&mut self, stop: &Arc<AtomicBool>) -> Option<&mut FileViewer> {
        let open = self.detail_mut()?.file_viewing.open.as_mut()?;
        if Arc::ptr_eq(&open.stop, stop) {
            return Some(open);
        }
        // One under a diagram of its text may still be saved for another app.
        let under = &mut open.under.as_mut()?.viewer;
        Arc::ptr_eq(&under.stop, stop).then_some(under)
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
                viewer.stage = Stage::Said(i18n::text(why).into());
                None
            }
        }
    }

    /// Shows what the file, whose bytes come with it, was read into by `format`, or why it was not.
    fn viewed_file_read(
        &mut self,
        stop: &Arc<AtomicBool>,
        format: &'static Format,
        read: Result<(Contents, Arc<Vec<u8>>), String>,
        cx: &mut Context<Self>,
    ) {
        let stops = self.detail_ref().map(|detail| detail.viewer_stops.clone());
        let (Some(viewer), Some(stops)) = (self.file_viewer_of(stop), stops) else {
            return;
        };
        viewer.stage = match read {
            Ok((Contents::Text(text), _)) if nothing_in(&viewer.name, &text) => {
                Stage::Said(i18n::text("viewer-empty").into())
            }
            Ok((Contents::Text(text), _)) => Stage::Text(Box::new(TextPane::new(&text, cx))),
            Ok((Contents::OnlyText { text, why }, _)) => {
                Stage::OnlyText(why.said().into(), Box::new(TextPane::new(&text, cx)))
            }
            Ok((Contents::Json(document), _)) => {
                let text = document.text();
                let text = (text.len() <= MAX_TEXT).then(|| Box::new(TextPane::new(text, cx)));
                let place = Place { stops, within: None };
                Stage::Drawn(View::json(document, place, cx), text)
            }
            Ok((Contents::Mermaid(diagram), _)) => {
                let text = Box::new(TextPane::new(&diagram.text, cx));
                let name = SharedString::from(viewer.name.clone());
                Stage::Drawn(Self::viewed_diagram(Drawing::new(diagram), name, stops, cx), Some(text))
            }
            Ok((Contents::Sheet { names, table }, bytes)) => {
                Stage::Sheets(Box::new(SheetsPane::new(format, bytes, names, table)))
            }
            Ok((Contents::Refused(why), _)) => Stage::Said(why.said().into()),
            Ok((Contents::Unknown, _)) if is_text_name(&viewer.name) => {
                Stage::Said(i18n::text("viewer-not-text").into())
            }
            Ok((Contents::Unknown, _)) => Stage::Said(i18n::text(NOT_SHOWN).into()),
            Err(why) => Stage::Said(why.into()),
        };
        cx.notify();
    }

    /// The text the Viewer shows, as [`Stage::text`] tells it.
    fn viewed_text(&mut self) -> Option<&mut TextPane> {
        let shown = self.files.source;
        let viewer = self.detail_mut()?.file_viewing.open.as_mut()?;
        let source = viewer.source.unwrap_or(shown);
        match &mut viewer.stage {
            Stage::Text(pane) | Stage::OnlyText(_, pane) => Some(pane.as_mut()),
            Stage::Drawn(_, pane) if source => pane.as_deref_mut(),
            _ => None,
        }
    }

    /// The keys that scroll the text of a file scroll what it is drawn as too, while no part of that takes them: whether
    /// `keystroke` was one of them.
    pub(super) fn viewed_view_key(&mut self, keystroke: &Keystroke, window: &Window, cx: &mut Context<Self>) -> bool {
        let on_button = self.presses_in_viewer("space", window);
        let taken = self
            .detail_ref()
            .and_then(|detail| detail.file_viewing.open.as_ref())
            .and_then(|viewer| viewer.stage.view(viewer.source(&self.files))?.scroll())
            .is_some_and(|scroll| scroll_by(scroll, keystroke, on_button));
        if taken {
            cx.notify();
        }
        taken
    }

    fn viewed_sheets(&mut self) -> Option<&mut SheetsPane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Sheets(pane) => Some(pane.as_mut()),
            _ => None,
        }
    }

    /// The table shown, whatever file it is of.
    fn viewed_table(&mut self) -> Option<&mut TablePane> {
        self.viewed_sheets()?.table_mut()
    }

    fn save_viewed_file(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.detail_mut().and_then(|detail| detail.file_viewing.open.as_mut()) else {
            return;
        };
        let Some(path) = viewer.path.clone() else {
            return;
        };
        viewer.saved = None;
        let name = local::local_name(&viewer.name);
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
        let Some(path) = viewer.path.clone() else {
            return;
        };
        let Some(remote) = self.remote(&path) else {
            return;
        };
        let (machine, session_id) = (remote.machine.clone(), remote.session_id.clone());
        if let Some(detail) = self.detail_mut() {
            detail.error = None;
            detail.notice = None;
        }
        if let Some(viewer) = self.file_viewer_of(&stop) {
            viewer.opening = true;
            viewer.opened = None;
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
                if let Ok(file) = &kept {
                    local::open(file, cx);
                }
                if let Some(detail) =
                    (this.detail_mut()).filter(|detail| detail.transcript.is_for(&machine, &session_id))
                {
                    let outcome: Outcome = match kept {
                        // Nothing tells whether an app opened it: there may be none for it.
                        Ok(file) => {
                            Ok(i18n::text_with("viewer-opened", [("file", file.display().to_string().into())]).into())
                        }
                        Err(error) => Err(i18n::text_with("viewer-not-opened", [("error", error.into())]).into()),
                    };
                    match &outcome {
                        Ok(said) => detail.notice = Some(said.clone()),
                        Err(said) => detail.error = Some(said.clone()),
                    }
                    if let Some(viewer) = viewer_on(detail, &path) {
                        viewer.opened = Some(outcome);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The mouse is pressed in the window, before anything drawn takes it.
    fn button_around_viewer(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        button_pressed(event, cx);
        self.press_around_viewer(event.click_count > 1, cx);
        // As in a page, the focus leaves the button it was on, no longer ringed: Space, to go on in the text, would press
        // it. What is pressed takes the focus where it has one of its own.
        let on_a_button = (self.detail_ref()).is_some_and(|d| is_open(d) && d.viewer_stops.focused(window));
        if on_a_button && self.field_in_focus(window, cx).is_none() {
            window.focus(&self.focus, cx);
        }
    }

    /// A key is pressed in the window, before anything takes it.
    pub(super) fn key_around_viewer(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let again = kept_down(cx);
        self.press_around_viewer(again, cx);
        // Nor does it press a button again and again, which is not told on X11 that it is only kept down.
        if again
            && self.detail_ref().is_some_and(is_open)
            && self.presses_in_viewer(&event.keystroke.key, window)
            && self.field_in_focus(window, cx).is_none()
        {
            cx.stop_propagation();
        }
    }

    /// Something is pressed, or is still what was (`again`): the second click of a double click, or a key kept down. What
    /// opened the Viewer, or closed it, does nothing more to what that brought: Enter would go on to close it, and Esc
    /// to stop the session.
    fn press_around_viewer(&mut self, again: bool, cx: &mut Context<Self>) {
        let Some(viewing) = self.detail_mut().map(|detail| &mut detail.file_viewing) else {
            return;
        };
        let open = viewing.open.as_ref().map(|viewer| &viewer.stop);
        if !again {
            viewing.at_press = open.cloned();
        } else if viewing.at_press.as_ref().map(Arc::as_ptr) != open.map(Arc::as_ptr) {
            cx.stop_propagation();
        }
    }

    /// The file at `path` of the session's folder is opened in the file panel, which is about to read it.
    pub(super) fn panel_file_asked(&mut self, path: &str, cx: &App) {
        self.set_panel_file(Some((path, PanelFileAt::Asked)));
        if let Some(detail) = self.detail_mut() {
            detail.file_viewing.asked_after = acts(cx);
        }
    }

    /// The panel is about to read its file again by itself, its working server being back. Pressed while that was away,
    /// maybe minutes ago, the file does not open over what the person has gone on to.
    pub(super) fn panel_file_read_again(&mut self) {
        if self.files.loading {
            return;
        }
        if let Some(detail) = self.detail_mut() {
            (detail.file_viewing.panel).take_if(|panel| panel.at == PanelFileAt::Asked);
        }
    }

    /// The panel read the file at `path`, and has what is in it to show, or not (`shown`): the Viewer then opens it, once,
    /// where gasho-daemon lets it be read, and the panel has a button for it ([`panel_file_button`]). An image is the
    /// panel's all the same, which says why it does not show it.
    pub(super) fn panel_file_read(&mut self, path: &str, shown: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_ref() else {
            return;
        };
        // None of this file when the panel went back to it, or its session was opened again.
        let asked = match &detail.file_viewing.panel {
            Some(panel) if panel.path == path => Some(panel.at),
            _ => None,
        };
        let full = (!shown && !is_previewed_image(path))
            .then(|| self.in_session_folder(path))
            .flatten();
        let Some(remote) = full.and_then(|full| self.remote(&full)) else {
            // Read again, it opens nothing.
            self.set_panel_file(None);
            return;
        };
        // Read again, it is asked for no more.
        if matches!(asked, Some(PanelFileAt::Checking { .. } | PanelFileAt::Readable)) {
            return;
        }
        let checking = PanelFileAt::Checking {
            opens: asked == Some(PanelFileAt::Asked),
        };
        self.set_panel_file(Some((path, checking)));
        let path = path.to_owned();
        let (machine, session_id) = (remote.machine.clone(), remote.session_id.clone());
        let size = cx
            .background_executor()
            .spawn(async move { (remote.size(), remote.path) });
        cx.spawn(async move |this, cx| {
            let (size, full) = size.await;
            this.update(cx, |this, cx| {
                // The next session may have a file at the same place in its folder.
                let known = (this.detail_ref())
                    .filter(|detail| detail.transcript.is_for(&machine, &session_id))
                    .and_then(|detail| detail.file_viewing.panel.as_ref());
                let Some(&PanelFile {
                    at: PanelFileAt::Checking { opens },
                    ..
                }) = known.filter(|panel| panel.path == path)
                else {
                    return;
                };
                cx.notify();
                let size = match size {
                    Ok(size) => size,
                    Err(hub::Error::Refused(_)) => return this.set_panel_file(None),
                    // It may be read the next time: the Viewer, opened by the button, says why it is not.
                    Err(_) => return this.set_panel_file(Some((&path, PanelFileAt::Readable))),
                };
                this.set_panel_file(Some((&path, PanelFileAt::Readable)));
                // Not once the person went on to anything else, which the Viewer would take the keys from and lie over,
                // nor over files of another app, dragged to where they are to be dropped. It closes the bubble too, with
                // what is written in it.
                if opens
                    && matches!(&this.panel, SidePanel::File { path: shown } if *shown == path)
                    // The usage details only show, and close as it opens.
                    && this.popover.is_none_or(|popover| popover == Popover::Usage)
                    && !(this.modal_open() || trial::plugin_dialog_open(this) || this.keys_beside_popover())
                    && !cx.has_active_drag()
                    && !this.written_in_bubble(cx)
                    && this
                        .detail_ref()
                        .is_some_and(|detail| !detail.viewing() && detail.file_viewing.asked_after == acts(cx))
                {
                    this.open_file_viewer(full, remote_file_name(&path).to_owned(), Some(size), cx);
                }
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

    fn set_panel_file(&mut self, file: Option<(&str, PanelFileAt)>) {
        if let Some(detail) = self.detail_mut() {
            detail.file_viewing.panel = file.map(|(path, at)| PanelFile {
                path: path.to_owned(),
                at,
            });
        }
    }
}

/// The way from the file panel, which cannot show the file at `path`, back to the Viewer, which was closed over it: a
/// button the keys come to by `stop`.
pub(super) fn panel_file_button(detail: &Detail, path: &str, stop: &Stop, cx: &Context<Root>) -> Option<AnyElement> {
    detail
        .file_viewing
        .panel
        .as_ref()
        .filter(|panel| panel.path == path && panel.at == PanelFileAt::Readable)?;
    let path = path.to_owned();
    let button = panel_button("panel-file-viewer", true)
        .debug_selector(|| "panel-file-viewer".into())
        .child(icon("maximize", 14., MUTED_FG()))
        .child(SharedString::from(i18n::text("viewer-open")));
    let press = act(cx, move |this, _, cx| {
        // The Viewer says why, when the file cannot be read any more.
        if let Some(full) = this.in_session_folder(&path) {
            this.open_file_viewer(full, remote_file_name(&path).to_owned(), None, cx);
        }
    });
    Some(stop.button(button, Some(press)).button_outline().into_any_element())
}

/// What is dimmer than the white of the text on the dark the Viewer lays over the window, which is dark in every theme:
/// a theme's own colors are for its ground, and a light one's are not read there.
fn dim() -> Rgba {
    rgba(0xffffffa1)
}

/// The Viewer over the whole window, as an image opens (`attached_image.rs`): the file's name and the close button above
/// the box of what is in it (70 % of the window high), and under it the file's kind and size, and what can be done with
/// it. The keys come to its buttons as to the image's. `window`: the window's size, which the box and the margins follow.
pub(super) fn render(root: &Root, online: bool, window: Size<Pixels>, cx: &Context<Root>) -> Option<AnyElement> {
    let detail = root.detail_ref()?;
    let viewer = detail.file_viewing.open.as_ref()?;
    // gasho-web's `sm:`, from 640px on: wider margins.
    let wide = window.width >= px(640.);
    let close = div()
        .id("file-viewer-close")
        .debug_selector(|| "file-viewer-close".into())
        .tooltip(tooltip::text_on_viewer(i18n::text("viewer-close")))
        .size(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover_now(|b| b.bg(rgba(0xffffff1a)))
        .child(icon("x", 20., rgba(0xffffffd9)));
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
                // It ends where the window's own buttons begin, which are drawn over it.
                .when(window_controls::shown(), |b| b.pr(px(window_controls::WIDTH + 8.)))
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
                    (detail.viewer_stops.stop("close", cx))
                        .button(close, Some(act(cx, |this, _, cx| this.step_out_of_viewer(cx))))
                        // `focus-visible:ring-white/60`, as the image's.
                        .ring_color(rgba(0xffffff99)),
                ),
        )
        .child(
            div()
                .id("file-viewer-body")
                .flex_1()
                .min_h_0()
                .scroll_down()
                .px(px(if wide { 16. } else { 8. }))
                .pb(px(if wide { 16. } else { 8. }))
                .flex()
                .flex_col()
                .gap_2()
                .child(render_stage(root, detail, viewer, window, cx))
                .child(render_info(root, detail, viewer, online, cx))
                .children(outcomes(viewer))
                .scrollbars(),
        );
    Some(
        enter::backdrop(
            "file-viewer-backdrop",
            watch_pointer(div())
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
        .w_full()
        .h(window.height * 0.7)
        // Less in a window too low for it and what is under it: what holds them would scroll along with what is in it.
        .min_h(px(120.))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .text_color(FOREGROUND());
    let source = viewer.source(&root.files);
    if let Some(view) = viewer.stage.view(source) {
        return stage.bg(SURFACE()).child(view.drawn());
    }
    if let Some(pane) = viewer.stage.text(source) {
        let why = match &viewer.stage {
            Stage::OnlyText(why, _) => Some(only_text(why)),
            _ => None,
        };
        let text = pane.render(&viewer.name, &root.files, detail, cx).into_any_element();
        // The text of a diagram opened from another comes over that one, which stays as it is.
        let name = if viewer.path.is_some() { "viewer" } else { "diagram" };
        return stage
            .bg(SURFACE())
            .children(why.map(|why| why.px_3().py_2().border_b_1().border_color(border())))
            .child(hold_fences(detail, name, Some(&pane.scroll), px(0.)))
            .child(text);
    }
    let said = match &viewer.stage {
        Stage::Sheets(pane) => return stage.bg(SURFACE()).child(pane.render(detail, cx)),
        Stage::Said(said) => said.clone(),
        _ => i18n::text("viewer-loading").into(),
    };
    let selector = format!("file-viewer-said {said}");
    stage
        // As under a text: the conversation, seen through the window's dark, would run into the words.
        .bg(SURFACE())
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
        Stage::Reading | Stage::Sheets(_) | Stage::Said(_) => (false, false),
    };
    let facts = viewer.path.is_some().then(|| {
        let facts = viewer.facts();
        let selector = format!("file-viewer-facts {facts}");
        div().debug_selector(move || selector).child(facts)
    });
    // A button waiting for what it was pressed for does nothing more and keeps the keys, as the image's 「保存」 does.
    let can_open = online && !viewer.opening;
    let open = viewer.opens_elsewhere().then(|| {
        let button = panel_button("file-viewer-open-elsewhere", can_open)
            .debug_selector(|| "file-viewer-open-elsewhere".into())
            .tooltip(tooltip::text_on_viewer(i18n::text("viewer-open-elsewhere-tip")))
            .child(icon("external-link", 14., dim()))
            .child(SharedString::from(if viewer.opening {
                i18n::text("viewer-opening")
            } else {
                i18n::text("viewer-open-elsewhere")
            }));
        let press = act(cx, |this, _, cx| this.open_viewed_file_elsewhere(cx));
        (detail.viewer_stops.stop("open-elsewhere", cx))
            .button(button, online.then_some(press))
            .button_outline()
    });
    // One file is saved at a time.
    let saving = detail.saving_file.is_some();
    let saving_it = (detail.saving_file.as_ref()).is_some_and(|(_, path)| viewer.path.as_ref() == Some(path));
    let can_save = online && !saving;
    let save = viewer.path.is_some().then(|| {
        let button = panel_button("file-viewer-save", can_save)
            .debug_selector(|| "file-viewer-save".into())
            .tooltip(tooltip::text_on_viewer(if saving && !saving_it {
                i18n::text("viewer-save-tip-busy")
            } else {
                i18n::text("viewer-save-tip")
            }))
            .child(icon("download", 14., dim()))
            .child(if saving_it {
                div()
                    .debug_selector(|| "file-viewer-saving".into())
                    .child(SharedString::from(i18n::text("viewer-saving")))
            } else {
                div().child(SharedString::from(i18n::text("viewer-save")))
            });
        let press = act(cx, move |this, _, cx| {
            if !saving {
                this.save_viewed_file(cx);
            }
        });
        (detail.viewer_stops.stop("save", cx))
            .button(button, online.then_some(press))
            .button_outline()
    });
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .tw_text_xs()
        .tabular_nums()
        .text_color(dim())
        .children(facts)
        // It goes to the right by itself, and the buttons with it.
        .when(text, |b| {
            let shown = drawn.then(|| viewer.source(&root.files));
            b.child(view_options_on_viewer(&root.files, shown, &detail.viewer_stops, cx))
        })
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

/// The Viewer, while the file at `path` is open in it, or under a diagram of its text.
fn viewer_on<'a>(detail: &'a mut Detail, path: &str) -> Option<&'a mut FileViewer> {
    let open = detail.file_viewing.open.as_mut()?;
    if open.path.as_deref() == Some(path) {
        return Some(open);
    }
    let under = &mut open.under.as_mut()?.viewer;
    (under.path.as_deref() == Some(path)).then_some(under)
}

/// The conversation was just told what came of saving the file at `path`: the Viewer says it as well, under that file.
pub(super) fn told_of(detail: &mut Detail, path: &str) {
    let failed = detail.error.clone().map(Err);
    let outcome = failed.or_else(|| detail.notice.clone().map(Ok));
    if let Some(viewer) = viewer_on(detail, path) {
        viewer.saved = outcome;
    }
}

/// What came of 「別のアプリで開く」 and 「保存」, each in a line of its own.
fn outcomes(viewer: &FileViewer) -> Vec<Div> {
    let line = |outcome: &Outcome| {
        let (said, color) = match outcome {
            Ok(said) => (said.clone(), rgba(0xffffffd9)),
            // `text-red-400`.
            Err(why) => (why.clone(), rgba(0xff6467ff)),
        };
        let selector = format!("file-viewer-outcome {said}");
        div()
            .debug_selector(move || selector)
            .flex_none()
            .tw_text_xs()
            .text_color(color)
            .child(said)
    };
    [&viewer.opened, &viewer.saved]
        .into_iter()
        .flatten()
        .map(line)
        .collect()
}
