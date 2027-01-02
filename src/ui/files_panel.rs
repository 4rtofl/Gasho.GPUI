// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use crate::ui::theme::{HIGHLIGHT, Tint, overlay, rgb, selected_bg, selected_fg};
use crate::ui::touch::{ScrollsAcross as _, ScrollsDown as _};
use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    ops::Range,
    rc::Rc,
    sync::Arc,
};

use gasho_gpui::{
    config::PanelFlags,
    file_editor::{Conflict, SaveMode},
    file_router::{FileKey, FileSource},
    file_text::{
        EditableText, base_name, decode_base64, format_bytes, is_markdown, is_svg, join_path, line_count, parent_path,
        path_steps,
    },
    i18n,
    image_view::{
        Point, Size, View, WHEEL_LINE, changed, fit_view, folder_images, is_previewed_image, movable, move_view,
        step_image, wheel_factor,
    },
    local_time,
    markdown::{Block, Html, parse},
    media_controller::Outcome,
    state::{CommandResult, DirEntry, DirListing, FileContent, FileImage, result_lost},
    usage::{now_ms, relative_time},
    worktree::basename,
};
use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, CursorStyle, DispatchPhase, Div, Entity, FocusHandle, Focusable,
    Font, FontWeight, ImageFormat, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit,
    PinchEvent, Pixels, PromptButton, PromptLevel, RenderImage, Rgba, ScrollEvent, ScrollHandle, SharedString,
    Stateful, Subscription, Task, TextRun, WeakEntity, Window, canvas, div, img, prelude::*, px, relative, rgba,
};

use super::anim::{GroupHoverExt, HoverColorsExt, Hovered};
use super::theme::TwText;
use super::{
    Detail, Link, Root, Screen, SidePanel,
    anim::{self, Slots},
    conversation_pick::TextPicks,
    detail::{self, markdown_body},
    dock_panel::{DockView, Heading, panel_button},
    file_reads::{FileReads, Reader},
    focus_ring::FocusRingExt,
    fonts::cjk_in_sans,
    icons::icon,
    input::{InputEvent, TextInput},
    lazy_rows::lazy_rows,
    media::Came,
    pick_text::Pick,
    reading,
    scrollbar::{ScrollbarsExt, vertical_bar_room},
    tab_stops::{LINK_KEYS, Stops, act},
    theme::{
        AMBER, AMBER_200, AMBER_400, BACKGROUND, EMERALD_400, FOREGROUND, MONO, MUTED_FG, MUTED_ON_GRAY, PRIMARY,
        PRIMARY_FG, RADIUS_LG, RADIUS_SM, RADIUS_XL, RED_400, RING, SKY_400, SURFACE, alpha, border, border_hover,
        edge, faint, soft,
    },
    tooltip, trial,
};

mod drafts;
#[cfg(feature = "canary")]
pub(super) mod encoding;

use drafts::{Drafts, Editing};

/// Beyond this many lines, a text is shown without line numbers (gasho-web's `MAX_NUMBERED_LINES`).
pub(super) const MAX_NUMBERED_LINES: usize = 5000;

struct CreateForm {
    input: Entity<TextInput>,
    _submitted: Subscription,
    error: Option<String>,
}

/// A new file on its way to be made, from the form of `folder`.
struct NewFile {
    folder: FileKey,
    path: String,
}

/// What a picture is drawn from: an image as gasho-daemon sends it, or an SVG's own text.
enum Picture {
    Image(FileImage),
    Svg(Vec<u8>),
}

enum PreviewImage {
    Loading,
    Ready(Arc<RenderImage>),
    Failed(String),
}

impl From<Came> for PreviewImage {
    fn from(read: Came) -> Self {
        match read {
            Outcome::Loaded(image) => Self::Ready(image),
            Outcome::Unsupported(mime) => Self::Failed(i18n::text_with(
                "images-why",
                [("why", detail::not_drawn(&mime).into())],
            )),
            Outcome::Failed => Self::Failed(i18n::text("images-not-read").into_owned()),
        }
    }
}

/// The text of the file read as the panel shows it, worked out once as it is read or saved.
pub(super) struct Shown {
    /// Without its BOM, its line breaks as `\n`.
    pub(super) text: SharedString,
    pub(super) line_count: usize,
    crlf: bool,
    lines: OnceCell<Rc<Lines>>,
    markdown: OnceCell<Vec<Block>>,
}

impl Shown {
    pub(super) fn new(text: &str) -> Self {
        let editable = EditableText::new(text);
        Self {
            line_count: line_count(text),
            crlf: editable.crlf,
            text: editable.value.into(),
            lines: OnceCell::new(),
            markdown: OnceCell::new(),
        }
    }

    pub(super) fn lines(&self) -> Rc<Lines> {
        self.lines
            .get_or_init(|| {
                let lines = self.text.split_terminator('\n');
                Rc::new(Lines::new(lines.map(|line| line.to_owned().into()).collect()))
            })
            .clone()
    }

    /// The Markdown of the file's text: `text`, the one this was worked out from, as it was read.
    pub(super) fn markdown(&self, text: &str) -> &[Block] {
        self.markdown
            .get_or_init(|| parse(text.strip_prefix('\u{feff}').unwrap_or(text), Html::Skip))
    }
}

/// The lines of a text view, and which of them is the widest in the font they were last drawn in.
pub(super) struct Lines {
    pub(super) lines: Vec<SharedString>,
    widest: RefCell<Option<(Font, Pixels, usize)>>,
}

impl Lines {
    pub(super) fn new(lines: Vec<SharedString>) -> Self {
        Self {
            lines,
            widest: RefCell::new(None),
        }
    }

    /// The widest line in the window's font, which the rows of a text that is not wrapped are as wide as.
    pub(super) fn widest(&self, window: &mut Window) -> usize {
        let style = window.text_style();
        let font = style.font();
        let font_size = style.font_size.to_pixels(window.rem_size());
        if let Some((known, size, widest)) = &*self.widest.borrow()
            && *known == font
            && *size == font_size
        {
            return *widest;
        }
        let mut widest = (Pixels::default(), 0);
        for (i, line) in self.lines.iter().enumerate().filter(|(_, line)| !line.is_empty()) {
            let run = TextRun {
                len: line.len(),
                font: font.clone(),
                color: style.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let runs = cjk_in_sans(line, vec![run]);
            let width = window.text_system().layout_line(line, font_size, &runs, None).width;
            if width > widest.0 {
                widest = (width, i);
            }
        }
        *self.widest.borrow_mut() = Some((font, font_size, widest.1));
        widest.1
    }
}

#[derive(Default)]
pub(super) struct Files {
    active: Option<(FileKey, bool)>,
    pub(super) dir: Option<DirListing>,
    pub(super) file: Option<FileContent>,
    /// When `dir` or `file` was read.
    pub(super) at: Option<f64>,
    /// The folders and files read, by where they are, shown at once when opened again while they are read afresh
    /// (gasho-web's `dirs` and `files` in its store).
    dirs: HashMap<FileKey, (DirListing, f64)>,
    reads: HashMap<FileKey, (FileContent, f64)>,
    /// The text of `file`.
    pub(super) shown: Option<Shown>,
    /// What that text is drawn as, beside its Markdown and its picture.
    pub(super) view: trial::PanelView,
    pub(super) colors: trial::FileColors,
    pub(super) error: Option<String>,
    pub(super) loading: bool,
    drafts: Drafts,
    /// By the ids of what asked for them.
    new_files: HashMap<String, NewFile>,
    create: Option<CreateForm>,
    pub(super) wrap: bool,
    pub(super) source: bool,
    image: Option<PreviewImage>,
    image_task: Option<Task<()>>,
    /// The listing of the open image's folder, for the images the arrows go to.
    siblings: Option<(FileKey, Vec<DirEntry>)>,
    /// Where the image is, once zoomed or moved; until then, it is fitted whole to the stage.
    image_view: Option<View>,
    /// The stage's bounds in the window, as last drawn.
    stage: Option<Bounds<Pixels>>,
    /// Where the pointer was as the image is dragged.
    image_drag: Option<gpui::Point<Pixels>>,
    /// The image's preview, which takes ← → to the other images of its folder.
    image_focus: Option<FocusHandle>,
    focus_image: bool,
    /// The image's frames, where it has several (the trial feature animated-images).
    pub(super) playback: trial::Playback,
    /// 「新しいファイル」, which gets the focus back as the form it opened closes without a file (gasho-web's
    /// `FolderPanel`).
    new_file_focus: Option<FocusHandle>,
    focus_new_file: bool,
    pub(super) scroll: ScrollHandle,
    /// What is picked of the text shown, to be copied.
    pub(super) pick: Pick,
    /// What is picked of the Markdown shown, to be copied.
    picks: TextPicks,
    /// The text shown, which takes Ctrl+C once it is clicked.
    text_focus: Option<FocusHandle>,
    #[cfg(feature = "canary")]
    encodings: encoding::Encodings,
    /// The folders over the list or the file, the rows of the list, and the parts of what a file is drawn as.
    pub(super) stops: Stops,
}

/// Puts what `kept` has of the files of the session `from` of `machine` under its new ID `to`, where it takes the place of
/// what was there.
fn move_kept<T>(kept: &mut HashMap<FileKey, T>, machine: &str, from: &str, to: &str) {
    let moved: Vec<_> = kept
        .extract_if(|key, _| key.machine == machine && key.session_id == from)
        .collect();
    kept.extend(moved.into_iter().map(|(key, of_file)| {
        let session_id = to.to_owned();
        (FileKey { session_id, ..key }, of_file)
    }));
}

impl Files {
    /// The files as the panel was left showing them (`gasho.files.wrap`, `gasho.files.source`).
    pub(super) fn new(flags: &PanelFlags) -> Self {
        Self {
            wrap: flags.files_wrap,
            source: flags.files_source,
            ..Self::default()
        }
    }

    /// The row of the list of the folder at `path` that has the focus.
    fn focused_entry(&self, path: &str, window: &Window) -> Option<usize> {
        let focused = self.stops.focused_id(window)?;
        let entry = focused.strip_prefix(ENTRY)?;
        (self.dir.as_ref()?.entries.iter()).position(|e| join_path(path, &e.name) == entry)
    }

    /// What is picked of the Markdown shown.
    pub(super) fn picked_text(&self) -> Option<String> {
        self.picks.text()
    }

    fn key(&self, folder: bool) -> Option<&FileKey> {
        self.active
            .as_ref()
            .filter(|(_, is_folder)| *is_folder == folder)
            .map(|(key, _)| key)
    }

    /// Reads the text now shown for what it is drawn as.
    fn read_view(&mut self, root: &WeakEntity<Root>, cx: &mut Context<DockView>) {
        let path = self.key(false).map(|key| key.path.clone()).unwrap_or_default();
        let text = self.shown.as_ref().map(|shown| &shown.text);
        self.view.read(&path, text, &self.stops, &self.scroll, root, cx);
    }

    fn draft(&self) -> Option<Editing<'_>> {
        self.drafts.get(self.key(false)?)
    }

    fn creating(&self) -> bool {
        self.key(true)
            .is_some_and(|key| self.new_files.values().any(|new| new.folder == *key))
    }

    /// What is written in the files of the session `from` of `machine`, and the encodings picked for them, put under its
    /// new ID `to` (gasho-web's `moveFileDrafts`).
    pub(super) fn move_drafts(&mut self, machine: &str, from: &str, to: &str) {
        self.drafts.move_session(machine, from, to);
        trial::move_file_encodings(self, machine, from, to);
    }

    /// The files once the registration ended: what is written in them, and how their text is shown.
    pub(super) fn signed_out(self) -> Self {
        Self {
            wrap: self.wrap,
            source: self.source,
            drafts: self.drafts,
            ..Self::default()
        }
    }

    pub(super) fn forget_drafts(&mut self) {
        self.drafts.forget();
    }

    /// The picture shown of the file at `path`: an image's, or an SVG's while its text is not asked for.
    fn picture(&self, path: &str) -> Option<&PreviewImage> {
        self.image.as_ref().filter(|_| !(self.source && is_svg(path)))
    }

    /// The image's size and the stage's, and where the image is in the stage; none until both are known.
    fn image_geometry(&self) -> Option<(Size, Bounds<Pixels>, View)> {
        let Some(PreviewImage::Ready(image)) = &self.image else {
            return None;
        };
        let bounds = self.stage?;
        let size = image.size(0);
        let natural = Size {
            width: size.width.0 as f32,
            height: size.height.0 as f32,
        };
        let stage = Size {
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        };
        if natural.width <= 0. || natural.height <= 0. || stage.width <= 0. || stage.height <= 0. {
            return None;
        }
        // A view kept from a stage of another size is put back within this one.
        let view = self.image_view.map_or_else(
            || fit_view(natural, stage),
            |view| move_view(view, natural, stage, 1., Point::default(), Point::default()),
        );
        Some((natural, bounds, view))
    }

    /// The images of the open file's folder and where it is among them, when there are others to go to.
    fn image_nav(&self, path: &str) -> Option<(Vec<String>, usize)> {
        let (folder, entries) = self.siblings.as_ref()?;
        let (file, false) = self.active.as_ref()? else {
            return None;
        };
        if file.path != path || !same_folder(folder, file) {
            return None;
        }
        let (paths, index) = folder_images(path, entries);
        index.filter(|_| paths.len() > 1).map(|index| (paths, index))
    }

    /// The connection is lost: whether what was being written was is not known.
    fn connection_lost(&mut self) {
        self.loading = false;
        for (_, new) in std::mem::take(&mut self.new_files) {
            if self.key(true) == Some(&new.folder)
                && let Some(form) = &mut self.create
            {
                form.error = Some(result_lost().into());
            }
        }
        self.drafts.connection_lost();
    }

    pub(super) fn release_image(&mut self, cx: &mut Context<DockView>) {
        self.image_task = None;
        self.playback = Default::default();
        if let Some(PreviewImage::Ready(image)) = self.image.take() {
            cx.defer(move |cx| cx.drop_image(image, None));
        }
    }
}

impl Root {
    pub(super) fn open_folder(&mut self, path: String, cx: &mut Context<Self>) {
        self.open_panel(SidePanel::Folder { path }, cx);
    }

    /// Opens the file or the `folder` at `path` from its row.
    fn open_entry(&mut self, path: &str, folder: bool, cx: &mut Context<Self>) {
        if folder {
            self.open_folder(path.to_owned(), cx);
        } else {
            // As on gasho-web, ← → then go on to the next image.
            let image = is_previewed_image(path);
            self.dock.update(cx, |dock, _| dock.files.focus_image = image);
            self.open_file(path.to_owned(), cx);
        }
    }

    pub(super) fn open_file(&mut self, path: String, cx: &mut Context<Self>) {
        trial::panel_file_asked(self, &path, cx);
        self.open_panel(SidePanel::File { path }, cx);
    }

    pub(super) fn panel_file_changed(&mut self, cx: &mut Context<Self>) {
        let active = self.panel_session().and_then(|(machine, session_id)| {
            let (path, folder) = match &self.panel {
                SidePanel::Folder { path } => (path, true),
                SidePanel::File { path } => (path, false),
                _ => return None,
            };
            Some((
                FileKey {
                    machine: machine.to_owned(),
                    session_id: session_id.to_owned(),
                    path: path.clone(),
                },
                folder,
            ))
        });
        if self.dock.read(cx).files.active != active {
            self.file_reads.forget(&Reader::Panel);
            self.file_reads.forget(&Reader::PanelImages);
        }
        self.dock.update(cx, |dock, cx| dock.show_files(active, cx));
    }

    /// The file open in the panel, read just now.
    pub(super) fn panel_file_received(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let file = trial::panel_file(file);
        let path = file.path.clone();
        let shown = file.text.is_some() || file.image.is_some();
        self.dock.update(cx, |dock, cx| dock.panel_file_received(file, cx));
        trial::panel_file_read(self, &path, shown, cx);
    }

    /// Asks for the listing of the open image's folder, for the images the arrows go to.
    pub(super) fn request_panel_images(&mut self) {
        let SidePanel::File { path } = &self.panel else {
            return;
        };
        let (Some((machine, session_id)), Screen::Connected(live)) = (self.panel_session(), &self.screen) else {
            return;
        };
        if is_previewed_image(path) && matches!(live.link, Link::Online) && live.panel_machine_connected() {
            let folder = FileSource::Folder(FileKey {
                machine: machine.to_owned(),
                session_id: session_id.to_owned(),
                path: parent_path(path).to_owned(),
            });
            // Without it, the image is shown all the same, with no arrows.
            self.read_source(folder, None, Reader::PanelImages).ok();
        }
    }

    /// Whether 「新しいファイル」 of the folder shown has the focus.
    pub(super) fn new_file_button_focused(&self, window: &Window, cx: &App) -> bool {
        matches!(self.panel, SidePanel::Folder { .. })
            && (self.dock.read(cx).files)
                .new_file_focus
                .as_ref()
                .is_some_and(|focus| focus.is_focused(window))
    }

    /// Whether the image shown, or a button under it, has the focus.
    pub(super) fn panel_image_focused(&self, window: &Window, cx: &App) -> bool {
        matches!(&self.panel, SidePanel::File { path } if is_previewed_image(path))
            && (self.dock.read(cx).files)
                .image_focus
                .as_ref()
                .is_some_and(|focus| focus.contains_focused(window, cx))
    }

    /// The image shown, where one of the buttons under it has the focus: it takes the keys as they go, while the file is
    /// read again.
    pub(super) fn panel_image_of_button(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let files = &self.dock.read(cx).files;
        let button = files.stops.focused_id(window)?;
        let image = files.image_focus.clone()?;
        (button.starts_with("frame-") && image.is_rendered(window)).then_some(image)
    }

    /// Whether the image shown goes on to other images of its folder: ← → are its keys then, also at the first or the
    /// last, where they go nowhere (gasho-web's `aria-keyshortcuts`, which `SessionPages` leaves the keys to).
    pub(super) fn panel_image_has_others(&self, cx: &App) -> bool {
        matches!(&self.panel, SidePanel::File { path } if self.dock.read(cx).files.image_nav(path).is_some())
    }

    /// Opens the image `by` steps from the open one in its folder (-1: the one before), if there is one.
    pub(super) fn step_panel_image(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let SidePanel::File { path } = &self.panel else {
            return false;
        };
        let Some(to) = (self.dock.read(cx).files)
            .image_nav(path)
            .and_then(|(paths, index)| step_image(&paths, index, by).map(str::to_owned))
        else {
            return false;
        };
        self.dock.update(cx, |dock, _| dock.files.focus_image = true);
        self.open_file(to, cx);
        true
    }

    /// Whether a file is being edited and not saved (gasho-web's `hasUnsavedFiles`).
    pub(super) fn unsaved_files(&self, cx: &App) -> bool {
        self.dock.read(cx).files.drafts.unsaved(cx)
    }

    /// Asks, while a file is being edited and not saved, whether to leave it, as gasho-web's `beforeunload` has
    /// Chromium ask before the page is closed or left: `leave` once the person says to, or at once when nothing is
    /// unsaved.
    pub(super) fn leave_unsaved(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        leave: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if !self.unsaved_files(cx) {
            return leave(self, window, cx);
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            &i18n::text("files-leave-title"),
            Some(&i18n::text("files-leave-detail")),
            &[
                PromptButton::Ok(i18n::text("files-leave").into()),
                PromptButton::Cancel(i18n::text("common-cancel").into()),
            ],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await == Ok(0) {
                this.update_in(cx, |this, window, cx| leave(this, window, cx)).ok();
            }
        })
        .detach();
    }

    /// Edits the file at `path` of the session s1 of m1 into `text`, not saved.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn write_file_for_test(&mut self, path: &str, text: &str, cx: &mut Context<Self>) {
        let key = FileKey {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: path.into(),
        };
        self.dock.update(cx, |dock, cx| {
            dock.edit_new_file(key.clone(), None, cx);
            let draft = dock.files.drafts.get(&key).expect("the editor");
            draft.input.update(cx, |input, cx| input.set_text(text, cx));
        });
    }

    /// What the file at `path` of the session s1 of m1 was edited into, while it is not saved.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn file_written_for_test(&self, path: &str, cx: &App) -> Option<String> {
        let key = FileKey {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: path.into(),
        };
        let draft = self.dock.read(cx).files.drafts.get(&key)?;
        Some(draft.input.read(cx).text().to_owned())
    }

    /// Writes how the file panel shows its text into `gpui.json`.
    fn keep_file_flags(&mut self, cx: &mut Context<Self>) {
        let files = &self.dock.read(cx).files;
        let (wrap, source) = (files.wrap, files.source);
        if let Err(e) = self.save_config(|saved| {
            saved.panel_flags.files_wrap = wrap;
            saved.panel_flags.files_source = source;
        }) {
            self.notice = Some(i18n::text_with("files-view-not-kept", [("error", e.into())]).into());
            cx.notify();
        }
    }

    pub(super) fn panel_file_connection_lost(&mut self, cx: &mut Context<Self>) {
        // The panel says so by itself, and the images of the replies are asked for again over the next connection.
        self.file_reads.connection_lost();
        self.dock.update(cx, |dock, _| dock.files.connection_lost());
        cx.notify();
    }

    pub(super) fn panel_file_input<'a>(&self, cx: &'a App) -> Option<&'a Entity<TextInput>> {
        let files = &self.dock.read(cx).files;
        (files.create.as_ref().map(|form| &form.input)).or_else(|| files.draft().map(|draft| draft.input))
    }

    pub(super) fn focus_panel_file_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asked = self.dock.update(cx, |dock, _| {
            let files = &mut dock.files;
            let image = std::mem::take(&mut files.focus_image).then(|| files.image_focus.clone());
            let new_file = std::mem::take(&mut files.focus_new_file).then(|| files.new_file_focus.clone());
            [image, new_file]
        });
        for focus in asked.into_iter().flatten().flatten() {
            window.focus(&focus, cx);
        }
    }

    pub(super) fn cancel_panel_creation(&mut self, cx: &mut Context<Self>) -> bool {
        let files = &self.dock.read(cx).files;
        if files.create.is_none() {
            return false;
        }
        if !files.creating() {
            self.dock.update(cx, |dock, _| {
                dock.files.create = None;
                dock.files.focus_new_file = true;
            });
            cx.notify();
        }
        true
    }

    fn files_online(&self) -> bool {
        match &self.screen {
            Screen::Connected(live) if matches!(live.link, Link::Online) => {
                live.open_session().is_some_and(|(m, _)| m.connected)
            }
            _ => false,
        }
    }

    pub(super) fn start_panel_creation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| TextInput::new(false, "", "memo.md", cx));
        let submitted = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::Submit => this.create_panel_file(cx),
            // As gasho-web's, typing again takes the error away, and 作る waits for a name.
            InputEvent::Edited => {
                this.say_of_creation(None, cx);
            }
            _ => {}
        });
        window.focus(&input.read(cx).focus_handle(cx), cx);
        self.dock.update(cx, |dock, _| {
            dock.files.create = Some(CreateForm {
                input,
                _submitted: submitted,
                error: None,
            });
        });
        cx.notify();
    }

    /// Says `error` in the form of a new file, or no longer one.
    fn say_of_creation(&self, error: Option<String>, cx: &mut App) {
        self.dock.update(cx, |dock, cx| {
            if let Some(form) = &mut dock.files.create {
                form.error = error;
            }
            cx.notify();
        });
    }

    pub(super) fn panel_file_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let reads = &mut self.file_reads;
        let answered = (self.dock).update(cx, |dock, cx| dock.file_written(request_id, result, reads, cx));
        match answered {
            None => return,
            Some(Written::Said) => {}
            Some(Written::Unread) => self.reload_panel(cx),
            Some(Written::Created(path)) => {
                self.open_file(path, cx);
                // gasho-web's `NewFileForm`: the editor opens at once, empty, to save over the version made.
                self.dock.update(cx, |dock, cx| {
                    if let Some(key) = dock.files.key(false).cloned() {
                        dock.edit_new_file(key, result.written.as_ref(), cx);
                    }
                });
            }
        }
        cx.notify();
    }

    pub(super) fn toggle_file_wrap(&mut self, cx: &mut Context<Self>) {
        self.dock.update(cx, |dock, cx| {
            let files = &mut dock.files;
            files.wrap = !files.wrap;
            // The lines are pieces of other sizes now: what was picked of them is let go.
            files.pick.ends = None;
            if let Some(draft) = files.draft() {
                draft
                    .input
                    .update(cx, |input, cx| input.set_editor_wrap(files.wrap, cx));
            }
            cx.notify();
        });
        self.redraw_viewer(cx);
        self.keep_file_flags(cx);
    }

    /// A file open over the window is shown as the panel shows one: it is drawn again with it.
    fn redraw_viewer(&self, cx: &mut App) {
        if self.detail_ref().is_some_and(|detail| detail.viewing()) {
            self.parts.redraw_overlays(cx);
        }
    }

    pub(super) fn set_file_source(&mut self, source: bool, cx: &mut Context<Self>) {
        if self.dock.read(cx).files.source == source {
            return;
        }
        self.dock.update(cx, |dock, cx| {
            dock.files.source = source;
            dock.files.pick.ends = None;
            dock.files.picks = TextPicks::default();
            cx.notify();
        });
        self.redraw_viewer(cx);
        self.keep_file_flags(cx);
    }

    /// A press in a file's Markdown starts picking its text, as [`Root::press_text`] does the conversation's.
    fn press_file_text(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.let_go_of_text(cx);
        self.dock.update(cx, |dock, cx| {
            (dock.files.picks).press(event.position, event.modifiers.shift, event.click_count);
            cx.notify();
        });
        if self.terminal_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// A press out of it lets go of what was picked of it.
    fn press_out_of_file_text(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == MouseButton::Left {
            self.let_go_of_file_text(cx);
        }
    }

    pub(super) fn let_go_of_file_text(&mut self, cx: &mut Context<Self>) {
        self.dock.update(cx, |dock, cx| dock.files.view.let_go(cx));
        if self.dock.read(cx).files.picks.clear() {
            App::notify(cx, self.dock.entity_id());
        }
    }
}

/// What is left to do once a file is written, or could not be.
enum Written {
    /// Nothing: the panel says it.
    Said,
    /// The file shown was saved by a gasho-daemon that does not say its version: it is read again.
    Unread,
    /// The file at this path was made: it opens.
    Created(String),
}

impl DockView {
    /// Shows the folder (true) or the file at `active`, or none.
    fn show_files(&mut self, active: Option<(FileKey, bool)>, cx: &mut Context<Self>) {
        if self.files.active == active {
            return;
        }
        let old = self.files.active.take();
        if let Some((old, false)) = &old {
            self.files.drafts.left(old, cx);
        }
        self.files.release_image(cx);
        // An image opened from its folder's list, or the next image of the same folder, keeps the listing it was in.
        let dir = self.files.dir.take();
        let siblings = self.files.siblings.take();
        self.files.siblings = match &active {
            Some((file, false)) => match (old, dir) {
                (Some((folder, true)), Some(dir)) if same_folder(&folder, file) => Some((folder, dir.entries)),
                _ => siblings.filter(|(folder, _)| same_folder(folder, file)),
            },
            _ => None,
        };
        if matches!(&active, Some((file, false)) if is_previewed_image(&file.path)) {
            self.files.image_focus.get_or_insert_with(|| cx.focus_handle());
        }
        if matches!(&active, Some((_, true))) {
            self.files.new_file_focus.get_or_insert_with(|| cx.focus_handle());
        }
        self.files.image_view = None;
        self.files.image_drag = None;
        // What was read there before is shown at once, while it is read again (gasho-web's store keeps it by its key).
        let (dir, file, at) = match &active {
            Some((key, true)) => match self.files.dirs.get(key) {
                Some((dir, at)) => (Some(dir.clone()), None, Some(*at)),
                None => (None, None, None),
            },
            Some((key, false)) => match self.files.reads.get(key) {
                Some((file, at)) => (None, Some(file.clone()), Some(*at)),
                None => (None, None, None),
            },
            None => (None, None, None),
        };
        self.files.active = active;
        self.files.dir = dir;
        self.files.at = at;
        self.files.scroll = ScrollHandle::new();
        self.files.shown = file.as_ref().and_then(|file| file.text.as_deref()).map(Shown::new);
        // The one before may be of the same path in another session.
        self.files.view = Default::default();
        self.files.read_view(&self.root, cx);
        self.files.colors.pause();
        let image = file.as_ref().and_then(trial::panel_image);
        self.files.file = file;
        if self.files.file.is_some() {
            self.files.text_focus.get_or_insert_with(|| cx.focus_handle());
            self.draw_panel_picture(image, cx);
        }
        self.files.error = None;
        self.files.loading = false;
        self.files.create = None;
        self.files.pick = Pick::default();
        self.files.picks = TextPicks::default();
        if let Some(draft) = self.files.draft() {
            let wrap = self.files.wrap;
            let scroll = self.files.scroll.clone();
            draft.input.update(cx, |input, cx| {
                input.set_outer_scroll(scroll);
                input.set_editor_wrap(wrap, cx);
            });
        }
    }

    pub(super) fn panel_file_received(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let file = trial::panel_file(file);
        let image = trial::panel_image(&file);
        let at = now_ms();
        if let Some((key, false)) = &self.files.active {
            self.files.reads.insert(key.clone(), (file.clone(), at));
        }
        // Read again as it was, an image is not drawn anew: one that moves would start again.
        let same = image.is_some()
            && matches!(self.files.image, Some(PreviewImage::Loading | PreviewImage::Ready(_)))
            && (self.files.file.as_ref()).is_some_and(|old| {
                old.path == file.path && old.image == file.image && old.other_image == file.other_image
            });
        self.files.at = Some(at);
        self.files.shown = file.text.as_deref().map(Shown::new);
        self.files.read_view(&self.root, cx);
        self.files.file = Some(file);
        self.files.text_focus.get_or_insert_with(|| cx.focus_handle());
        if !same {
            self.draw_panel_picture(image, cx);
        }
    }

    /// Draws the picture of the file read: the image gasho-daemon sent, or an SVG's from its text, as gasho-daemon
    /// sends an SVG as text. A save changes that text, so the SVG is drawn again then.
    fn draw_panel_picture(&mut self, image: Option<FileImage>, cx: &mut Context<Self>) {
        self.files.release_image(cx);
        let picture = match image {
            Some(image) => Some(Picture::Image(image)),
            None => self.files.file.as_ref().and_then(|file| {
                let text = file.text.as_deref().filter(|_| is_svg(&file.path))?;
                let text = text.strip_prefix('\u{feff}').unwrap_or(text);
                (!text.trim().is_empty()).then(|| Picture::Svg(text.as_bytes().to_vec()))
            }),
        };
        let Some(picture) = picture else {
            return;
        };
        self.files.image = Some(PreviewImage::Loading);
        let svg = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let (format, bytes) = match picture {
                Picture::Image(source) => {
                    let bytes = decode_base64(&source.data);
                    let read = (bytes.as_ref()).and_then(|bytes| trial::read_image(&source.mime, bytes, &svg));
                    if let Some(read) = read {
                        return PreviewImage::from(read);
                    }
                    let Some(format) = ImageFormat::from_mime_type(&source.mime) else {
                        return PreviewImage::Failed(i18n::text_with(
                            "files-image-format",
                            [("type", source.mime.as_str().into())],
                        ));
                    };
                    let Some(bytes) = bytes else {
                        return PreviewImage::Failed(i18n::text("files-image-unreadable").into());
                    };
                    (format, bytes)
                }
                Picture::Svg(bytes) => (ImageFormat::Svg, bytes),
            };
            match super::media::read_image(format, bytes, svg) {
                Ok(image) => PreviewImage::Ready(image),
                Err(error) => PreviewImage::Failed(i18n::text_with(
                    "files-image-not-decoded",
                    [("error", error.to_string().into())],
                )),
            }
        });
        self.files.image_task = Some(cx.spawn(async move |this, cx| {
            let image = work.await;
            this.update(cx, |this, cx| {
                this.files.image = Some(image);
                cx.notify();
            })
            .ok();
        }));
    }

    /// The listing of the folder open in the panel, read just now.
    pub(super) fn panel_folder_received(&mut self, dir: DirListing) {
        let at = now_ms();
        if let Some((key, true)) = &self.files.active {
            self.files.dirs.insert(key.clone(), (dir.clone(), at));
        }
        self.files.at = Some(at);
        self.files.dir = Some(dir);
    }

    /// The listing of the folder `path`, read for the image open in the panel.
    pub(super) fn panel_images_received(&mut self, path: String, entries: Vec<DirEntry>) {
        if let Some((file, false)) = &self.files.active {
            let folder = FileKey { path, ..file.clone() };
            if same_folder(&folder, file) {
                self.files.siblings = Some((folder, entries));
            }
        }
    }

    fn measure_panel_image(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if self.files.stage != Some(bounds) {
            self.files.stage = Some(bounds);
            cx.notify();
        }
    }

    /// Zooms the image by `factor` about `at` (in the window) and moves it by `by`.
    fn move_panel_image(&mut self, factor: f32, at: gpui::Point<Pixels>, by: Point, cx: &mut Context<Self>) {
        let Some((natural, bounds, view)) = self.files.image_geometry() else {
            return;
        };
        let stage = Size {
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        };
        let at = Point {
            x: f32::from(at.x - bounds.origin.x),
            y: f32::from(at.y - bounds.origin.y),
        };
        let next = move_view(view, natural, stage, factor, at, by);
        // A wheel turned down or a drag while the whole image is shown changes nothing, and it stays fitted.
        if changed(view, next) {
            self.files.image_view = Some(next);
            cx.notify();
        }
    }

    fn zoom_panel_image(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
        self.move_panel_image(
            wheel_factor(up, event.modifiers.control),
            event.position,
            Point::default(),
            cx,
        );
    }

    /// The pointer moved, wherever in the window: the image pressed goes with it.
    pub(super) fn drag_panel_image(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(last) = self.files.image_drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.stop_panel_image_drag(cx);
            return;
        }
        self.files.image_drag = Some(event.position);
        let by = Point {
            x: f32::from(event.position.x - last.x),
            y: f32::from(event.position.y - last.y),
        };
        self.move_panel_image(1., event.position, by, cx);
    }

    pub(super) fn stop_panel_image_drag(&mut self, cx: &mut Context<Self>) {
        if self.files.image_drag.take().is_some() {
            cx.notify();
        }
    }

    fn fit_panel_image(&mut self, cx: &mut Context<Self>) {
        self.files.image_view = None;
        cx.notify();
    }

    /// The answer to the write `request_id`, if it is one of the files': what is left to do of it. `reads` are told of
    /// the file written.
    fn file_written(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        reads: &mut FileReads,
        cx: &mut Context<Self>,
    ) -> Option<Written> {
        let Some(NewFile { folder, path }) = self.files.new_files.remove(request_id) else {
            return self.draft_answered(request_id, result, reads, cx);
        };
        if result.ok {
            reads.written(&FileKey {
                path: path.clone(),
                ..folder.clone()
            });
        }
        if self.files.key(true) != Some(&folder) {
            return None;
        }
        if result.ok {
            trial::forget_file_encoding(&mut self.files, &folder.machine, &folder.session_id, &path);
            return Some(Written::Created(path));
        }
        if let Some(form) = &mut self.files.create {
            form.error = Some(
                result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("files-not-created").into()),
            );
        }
        Some(Written::Said)
    }

    /// The pieces of the text shown, which a pick is made of: its lines, or the whole of it when it is shown wrapped
    /// without line numbers.
    fn panel_text_pieces(&self) -> Vec<SharedString> {
        let Some(shown) = &self.files.shown else {
            return Vec::new();
        };
        if self.files.wrap && shown.line_count > MAX_NUMBERED_LINES {
            vec![shown.text.clone()]
        } else {
            shown.lines().lines.clone()
        }
    }

    /// Ctrl+C (⌘C) copies what is picked of the text shown, and Ctrl+A (⌘A) picks all of it, as a browser's page.
    fn panel_text_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        match event.keystroke.key.as_str() {
            "c" => {
                if let Some(text) = self.files.pick.text(&self.panel_text_pieces()) {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "a" => {
                self.files.pick.all(&self.panel_text_pieces());
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

/// The panel's title, what is said under it (the session's machine and folder), and its buttons.
pub(super) fn heading(root: &Root, files: &Files, layer: &Slots, cx: &Context<Root>) -> Option<Heading> {
    let session = match &root.screen {
        Screen::Connected(live) => live.open_session(),
        _ => None,
    };
    let subtitle = session.map(|(machine, session)| i18n::in_a_row([&machine.name, &session.cwd]).into());
    let online = root.files_online();
    let (title, actions) = match &root.panel {
        SidePanel::Folder { .. } => (
            i18n::text("files-title").into(),
            folder_actions(files, online, layer, cx),
        ),
        SidePanel::File { path } => (
            base_name(path).to_owned().into(),
            file_actions(files, online, layer, cx),
        ),
        _ => return None,
    };
    Some(Heading {
        title,
        subtitle,
        actions,
        own: None,
    })
}

/// The files: beside the conversation, under their heading; `alone` in its place, whose heading is in the top bar.
pub(super) fn render(
    root: &Root,
    files: &Files,
    detail: &Detail,
    alone: bool,
    width: f32,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let session = match &root.screen {
        Screen::Connected(live) => live.open_session(),
        _ => None,
    };
    let unnamed = i18n::text("common-session");
    let name = session.map_or(&*unnamed, |(_, session)| basename(&session.cwd));
    let shown = Shows {
        online: root.files_online(),
        // As gasho-web, the working server known to be offline says so, by its name.
        offline: session
            .filter(|(machine, _)| !machine.connected)
            .map(|(machine, _)| i18n::text_with("common-is-offline", [("name", machine.name.as_str().into())])),
        now: now_ms(),
        times: shows_times(width, vertical_bar_room(&files.scroll)),
        encodings: matches!(&root.screen, Screen::Connected(live) if trial::file_encodings_taken(live)),
    };
    let (contents, said) = match &root.panel {
        SidePanel::Folder { path } => (render_folder(files, path, name, &shown, cx), None),
        SidePanel::File { path } => {
            let stage = (root.sidebar.window_height * 0.7).max(STAGE_MIN_HEIGHT);
            let file = render_file(files, detail, path, name, &shown, stage, cx);
            (file, files.view.said(path))
        }
        _ => return div().into_any_element(),
    };
    let heading = (!alone).then(|| heading(root, files, layer, cx)).flatten();
    let hold = trial::hold_text(detail, "panel", Some(&files.scroll), px(0.));
    div()
        .size_full()
        .min_w_0()
        .flex()
        .flex_col()
        .children(heading.map(|heading| heading.beside(cx)))
        .children(hold)
        .child(
            div()
                .id("files-panel-content")
                .debug_selector(|| "panel-content".into())
                .flex_1()
                .min_h_0()
                .scroll_down()
                // A sideways wheel moves the text and the image it is over, never the panel up and down, as Web's.
                .restrict_scroll_to_axis()
                .track_scroll(&files.scroll)
                .px_4()
                .py_4()
                .child(contents)
                .scrollbars()
                .handle(&files.scroll),
        )
        .children(said)
        .into_any_element()
}

/// The width inside the panel's padding (`px-4`) from which a file's row says when it was changed (gasho-web's `@xs`,
/// 20rem).
const TIMES_MIN_WIDTH: f32 = 320.;
const PADDING: f32 = 16.;

/// Whether a file's row says when it was changed, in a panel `panel_width` wide whose body gives up `bar` to its
/// scrollbar (gasho-web's `hidden @xs:inline`, measured on the body less its bar).
fn shows_times(panel_width: f32, bar: f32) -> bool {
    panel_width - PADDING * 2. - bar >= TIMES_MIN_WIDTH
}

/// What a file's row says of it: its size, and with `times`, when it was changed; nothing of the rest (gasho-web's
/// `EntryRow`).
fn entry_facts(entry: &DirEntry, now: f64, times: bool) -> Option<String> {
    let size = entry.size.filter(|_| entry.kind == "file" && !entry.outside)?;
    Some(match entry.mtime.filter(|_| times) {
        Some(at) => i18n::in_a_row([format_bytes(size), relative_time(at, now)]),
        None => format_bytes(size),
    })
}

/// What the panel's parts are drawn with: whether it can read and write, and what it says of an offline working server.
struct Shows {
    online: bool,
    offline: Option<String>,
    now: f64,
    /// A file's row says when it was changed.
    times: bool,
    /// The working server reads a file in the encoding asked for.
    encodings: bool,
}

fn folder_actions(files: &Files, online: bool, layer: &Slots, cx: &Context<Root>) -> Vec<AnyElement> {
    let can_create = online && files.create.is_none();
    vec![
        panel_button("new-panel-file", can_create)
            .text_color(FOREGROUND())
            .tooltip(tooltip::text(i18n::text("files-new-tip")))
            .child(icon("file-plus", 14., FOREGROUND()))
            .child(i18n::text("files-new"))
            .when(can_create, |b| {
                b.on_click(cx.listener(|this, _, window, cx| this.start_panel_creation(window, cx)))
            })
            .when_some(files.new_file_focus.as_ref(), |b, focus| b.track_focus(focus))
            .focus_ring(files.new_file_focus.as_ref())
            .into_any_element(),
        reload_button(online, files.loading, layer, cx).into_any_element(),
    ]
}

fn file_actions(files: &Files, online: bool, layer: &Slots, cx: &Context<Root>) -> Vec<AnyElement> {
    let writable = files
        .file
        .as_ref()
        .is_some_and(|file| file.writable && file.text.is_some());
    if let Some(draft) = files.draft() {
        let saving = draft.state.saving();
        let (dirty, composing) = draft.draw_buttons(cx);
        let can_save = online && writable && dirty && !composing && !saving;
        return vec![
            panel_button("cancel-panel-edit", !saving)
                .debug_selector(|| "cancel-panel-edit".into())
                .text_color(FOREGROUND())
                .child(i18n::text(if dirty { "files-stop-editing" } else { "common-close" }))
                .when(!saving, |b| {
                    b.on_click(cx.listener(|this, _, window, cx| this.discard_panel_draft(false, window, cx)))
                })
                .into_any_element(),
            // gasho-web's `cn(PANEL_BUTTON, "border-transparent bg-primary font-medium text-primary-foreground
            // hover:opacity-90")`, whose border still takes `border-hover` under the pointer; one that cannot be
            // pressed stays at half (`disabled:opacity-50`, which Tailwind puts after `hover:`).
            panel_button("save-panel-file", can_save)
                .debug_selector(|| "save-panel-file".into())
                .border_color(gpui::transparent_black())
                .bg(PRIMARY())
                .font_weight(FontWeight::MEDIUM)
                .text_color(PRIMARY_FG())
                .hover_now(move |b| {
                    let b = b.border_color(border_hover());
                    if can_save { b.opacity(0.9) } else { b }
                })
                .child(i18n::text(if saving { "common-saving" } else { "common-save" }))
                .tooltip(tooltip::text(i18n::text("files-save-tip")))
                .when(can_save, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.save_panel_file(cx)))
                })
                .into_any_element(),
        ];
    }
    let editable = |file: &&FileContent| file.text.is_some() && !trial::file_view_only(files);
    let edit = files.file.as_ref().filter(editable).map(|file| {
        let can_edit = online && writable;
        panel_button("edit-panel-file", can_edit)
            .debug_selector(|| "edit-panel-file".into())
            .text_color(FOREGROUND())
            .tooltip(tooltip::text(i18n::text(if file.writable {
                "files-edit-tip"
            } else {
                "files-edit-read-only"
            })))
            .child(icon("pencil", 14., FOREGROUND()))
            .child(i18n::text("files-edit"))
            .when(can_edit, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.edit_panel_file(cx)))
            })
            .into_any_element()
    });
    edit.into_iter()
        .chain([reload_button(online, files.loading, layer, cx).into_any_element()])
        .collect()
}

/// Reads the folder or the file again: its arrows turn while it is read (`animate-spin`).
fn reload_button(online: bool, loading: bool, layer: &Slots, cx: &Context<Root>) -> Hovered<gpui::Stateful<gpui::Div>> {
    let enabled = online && !loading;
    panel_button("reload-files-panel", enabled)
        .debug_selector(|| "reload-files-panel".into())
        .tooltip(tooltip::text(i18n::text("common-reload")))
        .child(if loading {
            anim::spinner("reload-files-panel-spin", "refresh-cw", 14., anim::dimmed(FOREGROUND()))
                .over(layer)
                .into_any_element()
        } else {
            icon("refresh-cw", 14., FOREGROUND()).into_any_element()
        })
        .when(enabled, |b| {
            b.on_click(cx.listener(|this, _, _, cx| this.reload_panel(cx)))
        })
}

/// Where the folder (and the file) is (gasho-web's `Breadcrumbs`): the session's folder, then each folder on the way,
/// each opening its folder, but the one shown.
fn breadcrumbs(
    files: &Files,
    root: &str,
    folder: &str,
    file: Option<&str>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let mut crumbs = vec![(root, "")];
    crumbs.extend(path_steps(folder));
    let separator = || icon("chevron-right", 14., MUTED_FG());
    div()
        .mx(px(-4.))
        .mb_3()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_y(px(2.))
        .tw_text_sm()
        .text_color(MUTED_FG())
        .children(crumbs.into_iter().enumerate().map(|(index, (name, path))| {
            let current = file.is_none() && path == folder;
            let path = path.to_owned();
            let group = SharedString::from(format!("files-crumb/{path}"));
            let stop = files.stops.stop_in(group.clone(), &files.scroll, cx);
            let color = if current { FOREGROUND() } else { MUTED_FG() };
            div()
                .flex_none()
                .max_w_full()
                .flex()
                .items_center()
                .when(index > 0, |b| b.child(separator()))
                .child(
                    div()
                        .id(group.clone())
                        .debug_selector(move || format!("files-crumb-{index}"))
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px_1()
                        .py(px(2.))
                        .rounded(px(RADIUS_SM))
                        .text_color(rgb(color))
                        .when(current, |b| b.font_weight(FontWeight::MEDIUM))
                        .when(path.is_empty(), |b| {
                            b.child(
                                icon("folder-open", 14., rgb(color))
                                    .group_hover_now(group.clone(), |icon| icon.text_color(FOREGROUND())),
                            )
                        })
                        .hover_group(group.clone())
                        .hover_now(move |b| {
                            if current {
                                b
                            } else {
                                b.bg(HIGHLIGHT()).text_color(FOREGROUND())
                            }
                        })
                        .when(!current, |b| {
                            let by_key = path.clone();
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.open_folder(path.clone(), cx)))
                                .child(stop.holder(
                                    LINK_KEYS,
                                    act(cx, move |this, _, cx| this.open_folder(by_key.clone(), cx)),
                                ))
                        })
                        .child(div().min_w_0().child(name.to_owned()))
                        .focus_ring(Some(&stop.focus))
                        .button_outline(),
                )
        }))
        .when_some(file, |b, file| {
            b.child(separator()).child(
                div()
                    .debug_selector(|| "files-crumb-file".into())
                    .flex_none()
                    .max_w_full()
                    .px_1()
                    .py(px(2.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(FOREGROUND())
                    .child(file.to_owned()),
            )
        })
}

fn render_folder(files: &Files, path: &str, root: &str, shows: &Shows, cx: &Context<Root>) -> AnyElement {
    let mut body = div().flex().flex_col().child(breadcrumbs(files, root, path, None, cx));
    if let Some(form) = &files.create {
        let busy = files.creating();
        // As gasho-web's, 作る waits for a name.
        let named = !form.input.read(cx).text().trim().is_empty();
        let can_create = shows.online && !busy && named;
        body =
            body.child(
                div()
                    .mb_3()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .p_3()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(message(i18n::text("files-new-name"), MUTED_FG()))
                            .child(form.input.clone()),
                    )
                    .when_some(form.error.clone(), |b, error| b.child(notice(error, RED_400)))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            // `BUTTON_SECONDARY` and `BUTTON_PRIMARY`, as gasho-web's dialogs.
                            .child(
                                super::dialogs::secondary("cancel-file-create", i18n::text("common-cancel"), !busy)
                                    .when(!busy, |b| {
                                        b.on_click(cx.listener(|this, _, _, cx| {
                                            this.cancel_panel_creation(cx);
                                        }))
                                    }),
                            )
                            .child(
                                super::dialogs::primary(
                                    "submit-file-create",
                                    i18n::text(if busy { "files-creating" } else { "files-create" }),
                                    can_create,
                                )
                                .debug_selector(|| "submit-file-create".into())
                                .when(can_create, |b| {
                                    b.on_click(cx.listener(|this, _, _, cx| this.create_panel_file(cx)))
                                }),
                            ),
                    ),
            );
    }

    let mut list = div()
        .flex()
        .flex_col()
        .gap_3()
        .children(read_notice(files, shows, files.dir.is_none()));
    if let Some(dir) = &files.dir {
        if dir.entries.is_empty() {
            list = list.child(notice(i18n::text("files-empty-folder"), MUTED_FG()));
        } else {
            let path = path.to_owned();
            let (now, times) = (shows.now, shows.times);
            let (listed, view) = (path.clone(), cx.entity());
            list = list.child(
                div()
                    .debug_selector(|| "folder-list".into())
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .overflow_hidden()
                    .child(
                        lazy_rows(
                            dir.entries.len(),
                            cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                                let files = &root.dock.read(cx).files;
                                let Some(dir) = &files.dir else {
                                    return Vec::new();
                                };
                                let first = rows.start;
                                dir.entries[rows]
                                    .iter()
                                    .enumerate()
                                    .map(|(i, entry)| folder_row(files, &path, entry, first + i, now, times, cx))
                                    .collect()
                            }),
                        )
                        .focused_from(move |window, cx| {
                            let dock = &view.read(cx).dock;
                            dock.read(cx).files.focused_entry(&listed, window)
                        }),
                    ),
            );
        }
        if dir.truncated {
            list = list.child(message(
                i18n::text_with("files-truncated", [("count", i18n::plain(dir.entries.len()))]),
                MUTED_FG(),
            ));
        }
    }
    if let Some(at) = files.at.filter(|_| files.dir.is_some()) {
        list = list.child(message(
            i18n::text_with("files-read-at", [("time", clock(at).into())]),
            MUTED_FG(),
        ));
    }
    body.child(list).into_any_element()
}

/// `at` as the time of day here: "09:07" (gasho-web's `toLocaleTimeString("ja-JP", { hour: "2-digit", minute:
/// "2-digit" })`).
fn clock(at: f64) -> String {
    local_time::clock_time(at, local_time::offset_seconds((at / 1000.) as i64))
}

/// What the id of a row of a folder's list begins with, before where its entry is.
const ENTRY: &str = "file-tree-entry/";

/// The row `index` of the list of the folder at `path` (gasho-web's `EntryRow`).
/// `times`: the row says when the file was changed.
fn folder_row(
    files: &Files,
    path: &str,
    entry: &DirEntry,
    index: usize,
    now: f64,
    times: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let folder = entry.kind == "dir";
    let file = entry.kind == "file";
    let next_path = join_path(path, &entry.name);
    let stop = (files.stops).stop_in(format!("{ENTRY}{next_path}"), &files.scroll, cx);
    let dirty = files.key(true).is_some_and(|origin| {
        let key = FileKey {
            path: next_path.clone(),
            ..origin.clone()
        };
        files.drafts.get(&key).is_some_and(|draft| draft.state.unsaved())
    });
    // What cannot be opened says why.
    let why = if entry.outside {
        Some("files-outside")
    } else if !(folder || file) {
        Some(if entry.link {
            "files-broken-link"
        } else {
            "files-cannot-open"
        })
    } else {
        None
    };
    let open = why.is_none();
    let metadata = entry_facts(entry, now, times);
    let row_icon = match (folder, file, entry.link) {
        (true, _, true) => "folder-symlink",
        (true, _, false) => "folder",
        (_, true, true) => "file-symlink",
        (_, true, false) if image_name(&entry.name) => "file-image",
        (_, true, false) => "file-text",
        _ => "file-question-mark",
    };
    div()
        .id(SharedString::from(format!("{ENTRY}{next_path}")))
        .relative()
        // `divide-y`: a line between the rows, the rows all as high (as the list measures them by the first).
        .pt(px(1.))
        .when(index > 0, |b| {
            b.child(div().absolute().top_0().left_0().right_0().h(px(1.)).bg(border()))
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px_3()
                .py_2()
                .when(!open, |b| b.opacity(0.6))
                .child(icon(row_icon, 16., rgb(if folder { rgb(SKY_400) } else { MUTED_FG() })))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .tw_text_sm()
                        .child(entry.name.clone()),
                )
                .when(dirty, |b| {
                    b.child(
                        message(i18n::text("files-unsaved"), AMBER_400)
                            .debug_selector({
                                let id = format!("file-unsaved/{next_path}");
                                move || id
                            })
                            .flex_none()
                            .whitespace_nowrap(),
                    )
                })
                .when_some(why, |b, why| {
                    b.child(message(i18n::text(why), MUTED_FG()).flex_none().whitespace_nowrap())
                })
                .when_some(metadata, |b, metadata| {
                    b.child(
                        message(metadata, MUTED_ON_GRAY())
                            .debug_selector({
                                let id = format!("file-facts/{next_path}");
                                move || id
                            })
                            .flex_none()
                            .whitespace_nowrap()
                            .tabular_nums(),
                    )
                }),
        )
        .when(entry.outside, |b| {
            b.tooltip(tooltip::text(i18n::text("files-outside-tip")))
        })
        .hover_now(move |b| if open { b.bg(HIGHLIGHT()) } else { b })
        .when(open, |b| {
            let by_key = next_path.clone();
            b.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.open_entry(&next_path, folder, cx)))
                .child(stop.holder(
                    LINK_KEYS,
                    act(cx, move |this, _, cx| this.open_entry(&by_key, folder, cx)),
                ))
        })
        .focus_ring(Some(&stop.focus))
        .button_outline()
        .into_any_element()
}

fn image_name(name: &str) -> bool {
    is_previewed_image(name)
        || base_name(name)
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("svg"))
}

fn same_folder(folder: &FileKey, file: &FileKey) -> bool {
    folder.machine == file.machine && folder.session_id == file.session_id && folder.path == parent_path(&file.path)
}

/// Markdown and SVG are shown, or as their text (表示・テキスト).
fn has_views(path: &str) -> bool {
    is_markdown(path) || is_svg(path)
}

#[allow(clippy::too_many_arguments)]
fn render_file(
    files: &Files,
    detail: &Detail,
    path: &str,
    root: &str,
    shows: &Shows,
    stage: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let file = files.file.as_ref();
    let draft = files.draft();
    let dirty = draft.is_some_and(|draft| draft.state.unsaved());
    let mut body =
        div()
            .flex()
            .flex_col()
            .child(breadcrumbs(files, root, parent_path(path), Some(base_name(path)), cx));

    if let Some(file) = file {
        let shown = files.shown.as_ref();
        let crlf = draft.map_or_else(|| shown.is_some_and(|shown| shown.crlf), |draft| draft.state.crlf());
        let lines = draft.map_or_else(
            || shown.map(|shown| shown.line_count),
            |draft| Some(draft.line_count(cx)),
        );
        body = body.child(
            div()
                .mb_3()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_2()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(div().tabular_nums().child(format_bytes(file.size)))
                .child(
                    div()
                        .id("panel-file-mtime")
                        .tooltip(tooltip::text(local_time::date_time(
                            file.mtime,
                            local_time::offset_seconds((file.mtime / 1000.) as i64),
                        )))
                        .child(i18n::text_with(
                            "files-changed",
                            [("time", relative_time(file.mtime, shows.now).into())],
                        )),
                )
                .when_some(lines, |b, lines| {
                    b.child(
                        div()
                            .tabular_nums()
                            .child(i18n::text_with("files-lines", [("count", i18n::plain(lines))])),
                    )
                })
                .when(crlf, |b| {
                    b.child(
                        div()
                            .id("panel-file-crlf")
                            .debug_selector(|| "panel-file-crlf".into())
                            .tooltip(tooltip::text(i18n::text(if trial::file_view_only(files) {
                                "files-crlf-view-only"
                            } else {
                                "files-crlf"
                            })))
                            .child("CRLF"),
                    )
                })
                .children(trial::file_encoding_in_line(files, shows.encodings, shows.online, cx))
                .when(!file.writable && !trial::file_view_only(files), |b| {
                    b.child(div().text_color(rgb(AMBER_400)).child(i18n::text("files-read-only")))
                })
                .when(dirty, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "file-unsaved".into())
                            .text_color(rgb(AMBER_400))
                            .child(i18n::text("files-unsaved-changes")),
                    )
                })
                .when(lines.is_some(), |b| {
                    // Over the text itself, it is drawn with that (`file_view`).
                    let stop = files.stops.stop_in("panel-file-viewer", &files.scroll, cx);
                    let viewer = draft.and_then(|_| trial::panel_file_button(detail, path, &stop, cx));
                    let drawn = has_views(path) || files.view.is_drawn();
                    b.child(view_options(files, drawn && draft.is_none(), cx))
                        .children(viewer)
                }),
        );
    }

    let mut rest =
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(read_notice(files, shows, file.is_none() && draft.is_none()));
    if let Some(draft) = draft {
        let state = draft.state;
        if let Some(conflict) = state.conflict(file) {
            let overwrite = shows.online && !state.saving() && file.is_some_and(|file| file.writable);
            rest = rest.child(conflict_notice(conflict, overwrite, !state.saving(), cx));
        }
        rest = rest
            .when_some(state.error(), |b, error| b.child(notice(error.to_owned(), RED_400)))
            .when_some(state.saved_at(), |b, at| {
                b.child(message(
                    i18n::text_with("files-saved", [("time", clock(at).into())]),
                    EMERALD_400,
                ))
            })
            .child(draft.input.clone());
    } else if let Some(file) = file {
        rest = rest.children(files.view.only_text()).child(file_view(
            files,
            path,
            file,
            detail,
            shows.encodings,
            stage,
            cx,
        ));
    }
    body.child(rest).into_any_element()
}

/// What the panel says of reading it, all at once as gasho-web says it: that the working server is offline, the error,
/// and that it is read while nothing is shown yet (`empty`).
fn read_notice(files: &Files, shows: &Shows, empty: bool) -> Vec<AnyElement> {
    let mut messages = Vec::new();
    if let Some(offline) = &shows.offline {
        messages.push(notice(offline.clone(), MUTED_FG()).into_any_element());
    }
    if let Some(error) = &files.error {
        messages.push(notice(error.clone(), RED_400).into_any_element());
    }
    if files.loading && empty {
        messages.push(notice(i18n::text("common-loading"), MUTED_FG()).into_any_element());
    }
    messages
}

/// A small line (`text-xs`).
fn message(text: impl Into<SharedString>, color: impl Tint) -> gpui::Div {
    div().tw_text_xs().text_color(color.tint()).child(text.into())
}

/// A line of what the panel says (`text-sm`).
fn notice(text: impl Into<SharedString>, color: impl Tint) -> gpui::Div {
    div().tw_text_sm().text_color(color.tint()).child(text.into())
}

/// The ways the text is shown, at the right of its line (gasho-web's `ViewToggle` and 折り返す).
pub(super) fn view_options(files: &Files, format_toggle: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    view_options_of(files, format_toggle.then_some(files.source), None, cx)
}

/// [`view_options`] under a file open in the Viewer: the keys come to them as to its other buttons, among `stops`, and
/// they are read on the dark it lays over the window, dark in every theme.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub(super) fn view_options_on_viewer(
    files: &Files,
    shown: Option<bool>,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    view_options_of(files, shown, Some(stops), cx)
}

/// `shown`: of a text also drawn as what it says, whether it is shown as its text.
fn view_options_of(
    files: &Files,
    shown: Option<bool>,
    viewer: Option<&Stops>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let wrap = files.wrap;
    let on_viewer = viewer.is_some();
    let (lit, muted, ground) = if on_viewer {
        (rgba(0xfffffffa), rgba(0xffffffa1), rgba(0xffffff1a))
    } else {
        (FOREGROUND(), MUTED_FG(), HIGHLIGHT())
    };
    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(6.))
        .when_some(shown, |b, shown| {
            b.child(view_toggle(
                "file",
                "file-source",
                shown,
                [lit, muted, ground, border()],
                |half, source| {
                    match viewer {
                        Some(stops) => (stops.stop(if source { "show-text" } else { "show-drawn" }, cx))
                            .button(
                                half,
                                Some(act(cx, move |root, _, cx| trial::show_viewed_source(root, source, cx))),
                            )
                            // Their box cuts what is drawn out of it.
                            .inset()
                            .ring_color(rgba(0xffffff99))
                            .into_any_element(),
                        None => half
                            .on_click(cx.listener(move |root, _, _, cx| root.set_file_source(source, cx)))
                            .into_any_element(),
                    }
                },
            ))
        })
        .child({
            let ink = if wrap { selected_fg(lit) } else { muted };
            let button = panel_button("file-wrap", true)
                .debug_selector(|| "file-wrap".into())
                .tooltip(tooltip::said(i18n::text("files-wrap-tip").into(), on_viewer))
                .text_color(ink)
                .when(wrap, |b| b.border_color(border_hover()).bg(selected_bg(ground)))
                .child(icon("wrap-text", 14., ink))
                .child(i18n::text("files-wrap"));
            match viewer {
                Some(stops) => (stops.stop("wrap", cx))
                    .button(button, Some(act(cx, |root, _, cx| root.toggle_file_wrap(cx))))
                    .button_outline()
                    .into_any_element(),
                None => button
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_file_wrap(cx)))
                    .into_any_element(),
            }
        })
}

/// 「表示」 and 「テキスト」 (gasho-web's `ViewToggle`), the second lit while the text is shown (`source`), in the colors of
/// the one lit, of the other, of the ground of the one lit and of the lines around them. `press` has each show its own.
/// `of`: what they are the halves for, in their ids.
pub(super) fn view_toggle(
    of: &str,
    selector: &'static str,
    source: bool,
    [lit, muted, ground, line]: [Rgba; 4],
    press: impl Fn(Hovered<Stateful<Div>>, bool) -> AnyElement,
) -> Div {
    let halves = [(false, "files-view", "eye"), (true, "files-source", "code")].map(|(text, label, name)| {
        let on = source == text;
        let color = if on { selected_fg(lit) } else { muted };
        let id = SharedString::from(format!("{of}-source-{}", usize::from(text)));
        let half = div()
            .id(id.clone())
            .debug_selector(move || format!("{selector}-{}", usize::from(text)))
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py_1()
            .when(text, |b| b.border_l_1().border_color(line))
            .text_color(color)
            .when(on, |b| b.bg(selected_bg(ground)))
            .cursor_pointer()
            .hover_group(id.clone())
            .hover_now(move |b| if on { b } else { b.text_color(lit) })
            .child(icon(name, 14., color).group_hover_now(id, move |icon| if on { icon } else { icon.text_color(lit) }))
            .child(i18n::text(label));
        press(half, text)
    });
    div()
        .flex()
        .overflow_hidden()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(line)
        .children(halves)
}

/// The file changed since editing started (gasho-web's `ConflictNotice`).
fn conflict_notice(conflict: Conflict, overwrite: bool, reload: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let said = i18n::text(match conflict {
        Conflict::Refused => "files-conflict-refused",
        Conflict::Changed => "files-conflict",
    });
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .px_3()
        .py(px(10.))
        .rounded(px(RADIUS_XL))
        .bg(soft(AMBER))
        .border_1()
        .border_color(edge(AMBER))
        .tw_text_sm()
        .text_color(rgb(AMBER_200))
        .child(said)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    panel_button("overwrite-panel-file", overwrite)
                        .debug_selector(|| "overwrite-panel-file".into())
                        .child(i18n::text("files-overwrite"))
                        .when(overwrite, |b| {
                            b.on_click(cx.listener(|this, _, _, cx| this.write_panel_file(SaveMode::Overwrite, cx)))
                        }),
                )
                .child(
                    panel_button("reload-conflicting-file", reload)
                        .debug_selector(|| "reload-conflicting-file".into())
                        .child(i18n::text("files-discard-and-reload"))
                        .when(reload, |b| {
                            b.on_click(cx.listener(|this, _, window, cx| this.discard_panel_draft(true, window, cx)))
                        }),
                ),
        )
}

/// A box of a picture (`rounded-xl border p-3` on gasho-web's ground that shows what is transparent).
fn picture_box() -> gpui::Div {
    div()
        .relative()
        .flex()
        .justify_center()
        .p_3()
        .overflow_hidden()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .child(checkerboard())
}

/// gasho-web's ground of a picture, which shows what of it is transparent (`repeating-conic-gradient(#ffffff0d 0% 25%,
/// transparent 0% 50%)` in squares of 16px): squares of 8px, every other one white at 5%, the first at its top left. In
/// one quad, as the panel is drawn again for each frame of an image that moves.
fn checkerboard() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, (), window, _| {
            const CELL: f32 = 8.;
            let squares = gpui::checkerboard(overlay(0x0d), CELL * window.scale_factor());
            // gpui leaves the first square out: it is one to the left, which the box cuts.
            let from = gpui::point(bounds.left() - px(CELL), bounds.top());
            window.paint_quad(gpui::fill(Bounds::from_corners(from, bounds.bottom_right()), squares));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Why the file at `path` is not shown, over the button of what else opens it, if anything does.
fn not_shown(
    why: impl Into<SharedString>,
    files: &Files,
    detail: &Detail,
    path: &str,
    cx: &Context<Root>,
) -> AnyElement {
    let why = notice(why, MUTED_FG());
    let stop = files.stops.stop_in("panel-file-viewer", &files.scroll, cx);
    match trial::panel_file_button(detail, path, &stop, cx) {
        Some(button) => div()
            .flex()
            .flex_col()
            .gap_3()
            .child(why)
            .child(div().flex().child(button))
            .into_any_element(),
        None => why.into_any_element(),
    }
}

fn file_view(
    files: &Files,
    path: &str,
    file: &FileContent,
    detail: &Detail,
    encodings: bool,
    stage: f32,
    cx: &Context<Root>,
) -> AnyElement {
    if is_previewed_image(path) {
        let notice = if let Some(why) = trial::no_panel_image(path, file) {
            Some(why)
        } else if files.image.is_some() {
            None
        } else if file.too_large {
            Some(i18n::text_with(
                "files-image-too-large",
                [("size", format_bytes(file.size).into())],
            ))
        } else {
            Some(i18n::text("files-image-not-read").into())
        };
        return image_preview(files, path, file.size, notice, stage, cx);
    }
    if file.too_large {
        return not_shown(
            i18n::text_with("files-too-large", [("size", format_bytes(file.size).into())]),
            files,
            detail,
            path,
            cx,
        );
    }
    if let Some(image) = files.picture(path) {
        return match image {
            PreviewImage::Loading => notice(i18n::text("files-image-loading"), MUTED_FG()).into_any_element(),
            PreviewImage::Failed(error) => notice(error.clone(), RED_400).into_any_element(),
            PreviewImage::Ready(image) => picture_box()
                .child(
                    img(image.clone())
                        .max_w_full()
                        .max_h(px(stage))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
        };
    }
    if let Some(why) = trial::file_unshown(files, encodings) {
        // A zip or a PDF is no text in any encoding, and is what the Viewer opens.
        return div()
            .debug_selector(|| "file-unshown".into())
            .child(not_shown(why, files, detail, path, cx))
            .into_any_element();
    }
    let (Some(text), Some(shown)) = (file.text.as_deref(), files.shown.as_ref()) else {
        return not_shown(i18n::text("files-not-text"), files, detail, path, cx);
    };
    if shown.text.is_empty() {
        return notice(i18n::text("files-empty-file"), MUTED_FG()).into_any_element();
    }
    if !files.source
        && let Some(view) = files.view.render(stage)
    {
        return view;
    }
    if is_markdown(path) && !files.source {
        files.picks.forget_drawn();
        return div()
            .min_w_0()
            .px_4()
            .py_3()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .child(if shown.text.trim().is_empty() {
                notice(i18n::text("files-empty-file"), MUTED_FG()).into_any_element()
            } else {
                let blocks = shown.markdown(text);
                trial::panel_drawn(detail, path, text, blocks);
                markdown_body("dock-file", blocks, detail, 1., &files.picks, cx)
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Root::press_file_text))
            .on_mouse_down_out(cx.listener(Root::press_out_of_file_text))
            .child(files.picks.over(files.scroll.clone()))
            .into_any_element();
    }
    let text = reading::left_to_right(text_view(files, path, shown, cx));
    let stop = files.stops.stop_in("panel-file-viewer", &files.scroll, cx);
    match trial::panel_file_button(detail, path, &stop, cx) {
        Some(button) => div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().flex().child(button))
            .child(text)
            .into_any_element(),
        None => text,
    }
}

/// The text's size and lines (`font-mono text-[12.5px] leading-[1.6]`).
pub(super) const TEXT_SIZE: f32 = 12.5;
pub(super) const LINE_HEIGHT: f32 = 20.;
/// A digit's width in the text's monospace font (`1ch`), about 0.6 of its size.
const DIGIT_WIDTH: f32 = TEXT_SIZE * 0.6;

/// How wide the line numbers are for `lines` lines (`calc(${digits}ch + 1.5rem)`, their padding in it).
pub(super) fn gutter_width(lines: usize) -> f32 {
    lines.max(1).to_string().len() as f32 * DIGIT_WIDTH + 24.
}

/// The text with its line numbers, which stay in place while long lines scroll sideways (gasho-web's `TextView`); its
/// text is picked out with the mouse and copied, and its numbers are not copied with it.
fn text_view(files: &Files, path: &str, shown: &Shown, cx: &Context<Root>) -> AnyElement {
    let numbered = shown.line_count <= MAX_NUMBERED_LINES;
    let wrap = files.wrap;
    let lines = shown.lines();
    let pieces = if wrap && !numbered { 1 } else { lines.lines.len() };
    let viewer = div()
        .id("panel-file-text")
        .debug_selector(|| "panel-file-text".into())
        .when_some(files.text_focus.as_ref(), |b, focus| b.track_focus(focus))
        .relative()
        .min_w_0()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .py_2()
        .text_size(px(TEXT_SIZE))
        .font_family(MONO)
        .line_height(px(LINE_HEIGHT))
        .cursor(CursorStyle::IBeam)
        .when(!wrap, |b| b.whitespace_nowrap())
        .child(files.pick.frame(pieces))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                if let Some(focus) = this.dock.read(cx).files.text_focus.clone() {
                    window.focus(&focus, cx);
                }
                this.dock.update(cx, |dock, cx| {
                    (dock.files.pick).press(event.position, event.modifiers.shift, event.click_count);
                    cx.notify();
                });
            }),
        )
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            this.dock.update(cx, |dock, cx| dock.panel_text_key(event, cx))
        }));
    files.colors.draw(path, &shown.text, cx);
    let follow = follow_pick(
        |root, cx, with| {
            root.dock
                .update(cx, |dock, _| with(&mut dock.files.pick, &dock.files.scroll))
        },
        cx,
    );
    if !numbered {
        // Too many lines to number (as gasho-web's `pre`).
        if wrap {
            return viewer
                .px_3()
                .child(files.colors.lines_from(0, files.pick.piece(0, shown.text.clone())))
                .child(follow)
                .into_any_element();
        }
        let widest = lines.clone();
        return viewer
            .child(
                sideways("panel-file-lines").child(
                    lazy_rows(
                        lines.lines.len(),
                        cx.processor(|root: &mut Root, rows: Range<usize>, _, cx| {
                            text_rows(&root.dock.read(cx).files, rows, false)
                        }),
                    )
                    .width_from(move |window, _| widest.widest(window)),
                ),
            )
            .child(follow)
            .into_any_element();
    }
    let gutter = gutter_width(lines.lines.len());
    if wrap {
        // Wrapped, a line takes as many rows as it needs, and its number stays beside it.
        return viewer
            .flex()
            .flex_col()
            .children(lines.lines.iter().enumerate().map(|(i, line)| {
                div().flex().min_h(px(LINE_HEIGHT)).child(line_number(i, gutter)).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pr_4()
                        .child(files.colors.lines_from(i, files.pick.piece(i, line.clone()))),
                )
            }))
            .child(follow)
            .into_any_element();
    }
    // The numbers apart from the lines, which scroll sideways under none of them (`sticky left-0`).
    let widest = lines.clone();
    viewer
        .flex()
        .child(
            div()
                .flex_none()
                .w(px(gutter))
                .child(lazy_rows(lines.lines.len(), move |rows, _, _| {
                    rows.map(|i| line_number(i, gutter).into_any_element()).collect()
                })),
        )
        .child(
            sideways("panel-file-lines").flex_1().child(
                lazy_rows(
                    lines.lines.len(),
                    cx.processor(|root: &mut Root, rows: Range<usize>, _, cx| {
                        text_rows(&root.dock.read(cx).files, rows, true)
                    }),
                )
                .width_from(move |window, _| widest.widest(window)),
            ),
        )
        .child(follow)
        .into_any_element()
}

/// What is done with the pick of a text, and with what scrolls it.
pub(super) type WithPick<'a> = &'a mut dyn FnMut(&mut Pick, &ScrollHandle) -> bool;

/// Moves the end of a text's pick as the pointer drags it anywhere in the window, until the button is let go, and
/// scrolls the text at each frame while it is near or past its top or bottom edge: drawn after the text's lines.
/// `with_pick` does what it is given to the pick, and to what scrolls the text, while it is shown: what that says, or else
/// false.
pub(super) fn follow_pick<T: 'static>(
    with_pick: fn(&mut T, &mut Context<T>, WithPick<'_>) -> bool,
    cx: &Context<T>,
) -> impl IntoElement + use<T> {
    let view = cx.weak_entity();
    let (moving, letting_go) = (view.clone(), view.clone());
    canvas(
        move |_, window, cx| {
            let follow =
                |view: &mut T, cx: &mut Context<T>| with_pick(view, cx, &mut |pick, scroll| pick.follow(scroll));
            // The text is gone with the window: nothing to follow.
            if view.update(cx, follow).unwrap_or(false) {
                window.request_animation_frame();
            }
        },
        move |_, (), window, _| {
            let view = window.current_view();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let moved = moving.update(cx, |text, cx| {
                    with_pick(text, cx, &mut |pick, scroll| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            pick.release();
                        }
                        pick.drag(event.position) || pick.to_scroll(scroll).is_some()
                    })
                });
                if moved.unwrap_or(false) {
                    cx.notify(view);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let release = |text: &mut T, cx: &mut Context<T>| {
                        with_pick(text, cx, &mut |pick, _| {
                            pick.release();
                            true
                        })
                    };
                    letting_go.update(cx, release).ok();
                }
            });
        },
    )
    .absolute()
}

/// A box of lines that scroll sideways, and not the wheel's way: the wheel scrolls the panel.
pub(super) fn sideways(id: &'static str) -> gpui::Stateful<gpui::Div> {
    let mut lines = div().id(id).min_w_0().scroll_across();
    lines.style().restrict_scroll_to_axis = Some(true);
    lines
}

/// The lines `rows` of the text shown, beside their numbers (`numbered`) or in the box's padding.
fn text_rows(files: &Files, rows: Range<usize>, numbered: bool) -> Vec<AnyElement> {
    let Some(shown) = &files.shown else {
        return Vec::new();
    };
    let lines = shown.lines();
    let pick = &files.pick;
    rows.filter_map(|i| {
        let line = lines.lines.get(i)?.clone();
        Some(
            div()
                .min_h(px(LINE_HEIGHT))
                .when(numbered, |b| b.pr_4())
                .when(!numbered, |b| b.px_3())
                .child(files.colors.lines_from(i, pick.piece(i, line)))
                .into_any_element(),
        )
    })
    .collect()
}

/// The number of the line `i` (from 0), `width` wide with its padding (`pl-3 pr-3 text-muted-foreground/50`).
pub(super) fn line_number(i: usize, width: f32) -> gpui::Div {
    div()
        .flex_none()
        .w(px(width))
        .h(px(LINE_HEIGHT))
        .px_3()
        .text_right()
        .text_color(faint(MUTED_FG(), 0x80))
        .child((i + 1).to_string())
}

#[cfg(all(test, target_os = "linux"))]
mod draft_tests;
#[cfg(all(test, target_os = "linux"))]
mod key_tests;
#[cfg(all(test, target_os = "linux"))]
mod picked;

#[cfg(all(test, target_os = "linux"))]
mod svg_tests {
    use std::time::Duration;

    use serde_json::json;

    use super::super::tests::root_for_test;
    use super::*;

    const SVG: &str =
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4"/></svg>"#;
    /// A 1×1 PNG.
    const PNG: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

    fn read(path: &str, body: serde_json::Value) -> FileContent {
        let mut file = json!({"path": path, "size": 1, "mtime": 0, "writable": true});
        file.as_object_mut().unwrap().extend(body.as_object().unwrap().clone());
        serde_json::from_value(file).unwrap()
    }

    /// The picture of the file at `path` once it is drawn: `None` when the panel shows no picture of it.
    async fn drawn(root: &Entity<Root>, path: &'static str, cx: &mut gpui::AsyncApp) -> Option<bool> {
        loop {
            let picture = root.read_with(cx, |root, cx| match root.dock.read(cx).files.picture(path) {
                Some(PreviewImage::Loading) => None,
                Some(PreviewImage::Ready(_)) => Some(Some(true)),
                Some(PreviewImage::Failed(_)) => Some(Some(false)),
                None => Some(None),
            });
            if let Some(picture) = picture {
                return picture;
            }
            cx.background_executor().timer(Duration::from_millis(10)).await;
        }
    }

    #[test]
    fn markdown_and_svg_have_views_and_other_images_do_not() {
        assert!(has_views("README.md"));
        assert!(has_views("logo.SVG"));
        assert!(!has_views("logo.png"));
        assert!(!has_views("main.rs"));
    }

    #[test]
    fn an_svg_shows_the_picture_drawn_from_its_text_or_the_text_and_a_png_only_its_picture() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                // gasho-daemon sends an SVG as text, and it may start with a BOM.
                root.dock.update(cx, |dock, cx| {
                    dock.panel_file_received(read("logo.svg", json!({"text": format!("\u{feff}{SVG}")})), cx)
                });
            });
            cx.spawn(async move |cx| {
                assert_eq!(drawn(&root, "logo.svg", cx).await, Some(true), "表示 shows the picture");
                set_source(&root, true, cx);
                assert_eq!(drawn(&root, "logo.svg", cx).await, None, "テキスト shows the text");
                set_source(&root, false, cx);
                assert_eq!(drawn(&root, "logo.svg", cx).await, Some(true), "表示 again");
                // As a save leaves the text written in the file read.
                root.update(cx, |root, cx| {
                    root.dock.update(cx, |dock, cx| {
                        dock.files.file.as_mut().unwrap().text = Some("<svg".into());
                        dock.draw_panel_picture(None, cx);
                    });
                });
                assert_eq!(
                    drawn(&root, "logo.svg", cx).await,
                    Some(false),
                    "the text saved is drawn"
                );

                root.update(cx, |root, cx| {
                    root.dock.update(cx, |dock, cx| {
                        dock.panel_file_received(read("notes.md", json!({"text": "# 見出し"})), cx)
                    });
                });
                assert_eq!(drawn(&root, "notes.md", cx).await, None, "Markdown has no picture");

                root.update(cx, |root, cx| {
                    root.dock.update(cx, |dock, cx| {
                        dock.panel_file_received(read("empty.svg", json!({"text": "\n"})), cx)
                    });
                });
                assert_eq!(
                    drawn(&root, "empty.svg", cx).await,
                    None,
                    "an empty SVG shows that it is empty"
                );

                root.update(cx, |root, cx| {
                    root.dock.update(cx, |dock, cx| {
                        dock.files.source = true;
                        dock.panel_file_received(
                            read("dot.png", json!({"image": {"mime": "image/png", "data": PNG}})),
                            cx,
                        );
                    });
                });
                assert_eq!(
                    drawn(&root, "dot.png", cx).await,
                    Some(true),
                    "a PNG shows its picture whatever is picked"
                );

                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    }

    /// Where the session's working server is connected, for the panel's file to be saved.
    fn online(root: &mut Root) {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }]))
        .unwrap();
    }

    fn set_source(root: &Entity<Root>, source: bool, cx: &mut gpui::AsyncApp) {
        root.update(cx, |root, cx| {
            root.dock.update(cx, |dock, _| dock.files.source = source)
        });
    }

    /// The width of the picture of `path` over its height, once drawn.
    fn shape(root: &Root, path: &str, cx: &App) -> f32 {
        match root.dock.read(cx).files.picture(path) {
            Some(PreviewImage::Ready(image)) => {
                let size = image.size(0);
                size.width.0 as f32 / size.height.0 as f32
            }
            _ => panic!("the picture of {path} is not drawn"),
        }
    }

    // 4rtofl/Gasho.Epic#489: an SVG saved from the editor is drawn again from the text written, once gasho-hub says it
    // was written; a save refused leaves the picture as it was.
    #[test]
    fn an_svg_saved_is_drawn_again_from_the_text_written() {
        use super::super::test_hub::ws_hub;
        use super::super::tests::connect_for_test;

        const WIDE: &str =
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="6"><rect width="8" height="6"/></svg>"#;

        gpui_platform::headless().run(|cx| {
            let (url, next) = ws_hub(&["file.write"]);
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                online(root);
                connect_for_test(root, &url, cx);
                root.open_file("logo.svg".into(), cx);
                root.dock.update(cx, |dock, cx| {
                    dock.panel_file_received(read("logo.svg", json!({"text": SVG, "hash": "h1"})), cx)
                });
            });
            cx.spawn(async move |cx| {
                assert_eq!(drawn(&root, "logo.svg", cx).await, Some(true));
                assert_eq!(root.read_with(cx, |root, cx| shape(root, "logo.svg", cx)), 1.);
                let save = |root: &Entity<Root>, cx: &mut gpui::AsyncApp| {
                    root.update(cx, |root, cx| root.save_panel_file(cx));
                    let wire = next();
                    assert_eq!((&wire["path"], &wire["content"]), (&json!("logo.svg"), &json!(WIDE)));
                    wire["requestId"].as_str().unwrap().to_owned()
                };
                root.update(cx, |root, cx| {
                    root.edit_panel_file(cx);
                    let input = root
                        .dock
                        .read(cx)
                        .files
                        .draft()
                        .expect("the editor is open")
                        .input
                        .clone();
                    input.update(cx, |input, cx| input.set_text(WIDE, cx));
                });

                // Refused: the picture stays as it was drawn.
                let refused = save(&root, cx);
                root.update(cx, |root, cx| {
                    let result: CommandResult =
                        serde_json::from_value(json!({"ok": false, "error": "書けません"})).unwrap();
                    root.panel_file_result(&refused, &result, cx);
                    assert!(matches!(
                        root.dock.read(cx).files.picture("logo.svg"),
                        Some(PreviewImage::Ready(_))
                    ));
                    assert_eq!(shape(root, "logo.svg", cx), 1.);
                });

                // Written: drawn again from the text saved.
                let written = save(&root, cx);
                root.update(cx, |root, cx| {
                    let result: CommandResult = serde_json::from_value(json!({
                        "ok": true, "written": {"hash": "h2", "size": WIDE.len(), "mtime": 1}
                    }))
                    .unwrap();
                    root.panel_file_result(&written, &result, cx);
                    assert!(matches!(
                        root.dock.read(cx).files.picture("logo.svg"),
                        Some(PreviewImage::Loading)
                    ));
                });
                assert_eq!(drawn(&root, "logo.svg", cx).await, Some(true));
                assert_eq!(root.read_with(cx, |root, cx| shape(root, "logo.svg", cx)), 8. / 6.);

                root.update(cx, |root, _| {
                    if let Screen::Connected(live) = &mut root.screen
                        && let Some((client, _)) = live.ws.take()
                    {
                        client.join();
                    }
                });
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    }

    // Condition 7 of 4rtofl/Gasho.GPUI#730: a JSON is edited as its text, and drawn again as it is saved.
    #[cfg(feature = "canary")]
    #[test]
    fn a_json_saved_is_drawn_again_from_the_text_written() {
        use super::super::test_hub::ws_hub;
        use super::super::tests::connect_for_test;

        gpui_platform::headless().run(|cx| {
            let (url, next) = ws_hub(&["file.write"]);
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                online(root);
                connect_for_test(root, &url, cx);
                root.open_file("a.json".into(), cx);
                root.dock.update(cx, |dock, cx| {
                    dock.panel_file_received(read("a.json", json!({"text": "[1]", "hash": "h1"})), cx)
                });
                assert!(root.dock.read(cx).files.view.is_drawn());
                assert!(trial::file_field(root, cx).is_some(), "its search may have the keys");

                root.edit_panel_file(cx);
                assert!(
                    trial::file_field(root, cx).is_none(),
                    "it is not seen while the text is edited"
                );
                for (text, drawn) in [("[1, 2", false), ("[1, 2]", true)] {
                    let input = root
                        .dock
                        .read(cx)
                        .files
                        .draft()
                        .expect("the editor is open")
                        .input
                        .clone();
                    input.update(cx, |input, cx| input.set_text(text, cx));
                    root.save_panel_file(cx);
                    let wire = next();
                    assert_eq!((&wire["path"], &wire["content"]), (&json!("a.json"), &json!(text)));
                    let result: CommandResult = serde_json::from_value(json!({
                        "ok": true, "written": {"hash": text, "size": text.len(), "mtime": 1}
                    }))
                    .unwrap();
                    root.panel_file_result(wire["requestId"].as_str().unwrap(), &result, cx);
                    let view = &root.dock.read(cx).files.view;
                    assert_eq!(view.is_drawn(), drawn, "{text}");
                    assert_eq!(view.only_text().is_some(), !drawn, "{text}");
                }
                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#489: while the text is edited, 表示・テキスト is not offered; it shows the text being edited.
    #[test]
    fn the_views_are_not_offered_while_the_text_is_edited() {
        use gpui::TestAppContext;

        use super::super::parts::window_for_test;

        for path in ["logo.svg", "notes.md"] {
            let mut app = TestAppContext::single();
            let (root, cx) = window_for_test(&mut app, |cx| {
                let mut root = root_for_test("m1", "s1", cx);
                online(&mut root);
                root
            });
            cx.simulate_resize(gpui::size(px(1400.), px(900.)));
            let text = if path.ends_with(".svg") { SVG } else { "# 見出し" };
            root.update(cx, |root, cx| {
                root.open_file(path.into(), cx);
                root.dock.update(cx, |dock, cx| {
                    dock.panel_file_received(read(path, json!({"text": text, "hash": "h1"})), cx)
                });
            });
            cx.run_until_parked();
            for view in ["file-source-0", "file-source-1"] {
                assert!(cx.debug_bounds(view).is_some(), "{view} of {path}");
            }

            root.update(cx, |root, cx| root.edit_panel_file(cx));
            cx.run_until_parked();
            assert!(root.read_with(cx, |root, cx| root.dock.read(cx).files.draft().is_some()));
            for view in ["file-source-0", "file-source-1"] {
                assert!(cx.debug_bounds(view).is_none(), "{view} of {path} while edited");
            }
        }
    }
}

/// The stage's least height, for a window too low for 70% of it to show an image (`h-[70vh]`).
const STAGE_MIN_HEIGHT: f32 = 240.;

/// An image of the panel, at `path`: in a stage where the wheel zooms it and a drag moves it, with arrows to the other
/// images of its folder. `notice`: what is shown in its place when it is too large.
fn image_preview(
    files: &Files,
    path: &str,
    size: u64,
    said: Option<String>,
    height: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let nav = files.image_nav(path);
    let geometry = files.image_geometry();
    // gasho-web's `BOX`: 70% of the window high, on the ground that shows what is transparent.
    let stage = div()
        .id("panel-image-stage")
        .relative()
        .w_full()
        .h(px(height))
        .overflow_hidden()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .child(checkerboard());
    let saying = |stage: gpui::Stateful<gpui::Div>, text: SharedString| {
        stage
            .flex()
            .items_center()
            .justify_center()
            .px(px(56.))
            .py(px(24.))
            .child(trial::on_lines(
                notice(text, MUTED_FG())
                    .text_center()
                    .debug_selector(|| "panel-image-said".into()),
            ))
    };
    let controls = match (&files.image, &said) {
        (Some(PreviewImage::Ready(image)), None) => {
            let stop = |id: &'static str| files.stops.stop_in(id, &files.scroll, cx);
            let (color, ring) = (rgb(FOREGROUND()), alpha(RING(), 0x80));
            trial::frame_controls(&files.playback, image, color, ring, false, stop, cx)
        }
        _ => None,
    };
    let stage = match (&files.image, said) {
        (_, Some(said)) => saying(stage, said.into()),
        (Some(PreviewImage::Loading), _) | (None, _) => saying(stage, i18n::text("files-image-loading").into()),
        (Some(PreviewImage::Failed(error)), _) => saying(stage, error.clone().into()),
        (Some(PreviewImage::Ready(image)), _) => {
            let root = cx.entity().downgrade();
            let dragging = files.image_drag.is_some();
            stage
                .debug_selector(|| "panel-picture".into())
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            cx.defer(move |cx| {
                                let _ = root.update(cx, |this, cx| {
                                    this.dock.update(cx, |dock, cx| dock.measure_panel_image(bounds, cx))
                                });
                            });
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .when_some(geometry, |b, (natural, bounds, view)| {
                    let stage = Size {
                        width: f32::from(bounds.size.width),
                        height: f32::from(bounds.size.height),
                    };
                    b.when(movable(view, natural, stage), |b| {
                        b.cursor(if dragging {
                            CursorStyle::ClosedHand
                        } else {
                            CursorStyle::OpenHand
                        })
                    })
                    .child(trial::played(
                        &files.playback,
                        image,
                        img(image.clone())
                            .absolute()
                            .left(px(view.x))
                            .top(px(view.y))
                            .w(px(natural.width * view.scale))
                            .h(px(natural.height * view.scale))
                            .object_fit(ObjectFit::Fill),
                    ))
                })
                // The wheel zooms the image, and does not scroll the panel.
                .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                    this.dock.update(cx, |dock, cx| dock.zoom_panel_image(event, cx));
                    cx.stop_propagation();
                }))
                // A trackpad's pinch zooms it too, as gasho-web's `gesturechange`.
                .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                    this.dock.update(cx, |dock, cx| {
                        dock.move_panel_image(1. + event.delta, event.position, Point::default(), cx)
                    });
                    cx.stop_propagation();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.dock.update(cx, |dock, cx| {
                            dock.files.image_drag = Some(event.position);
                            cx.notify();
                        });
                    }),
                )
        }
    };
    let position = nav
        .as_ref()
        .map(|(paths, index)| format!("{} / {}", index + 1, paths.len()));
    let arrows = nav.map(|(paths, index)| {
        [(-1, "chevron-left"), (1, "chevron-right")].map(|(by, name)| {
            let enabled = step_image(&paths, index, by).is_some();
            div()
                .id(SharedString::from(format!("panel-image-step/{by}")))
                .tooltip(tooltip::text(i18n::text(if by < 0 {
                    "files-image-previous"
                } else {
                    "files-image-next"
                })))
                .absolute()
                .top(relative(0.5))
                .mt(px(-18.))
                .when(by < 0, |b| b.left_2())
                .when(by > 0, |b| b.right_2())
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(border())
                .bg(alpha(BACKGROUND(), 0xcc))
                .hover_now(move |b| if enabled { b.bg(HIGHLIGHT()) } else { b })
                .when(enabled, |b| {
                    b.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                        this.step_panel_image(by, cx);
                    }))
                })
                .when(!enabled, |b| b.opacity(0.3))
                .child(icon(name, 20., FOREGROUND()))
        })
    });
    let note = match &files.image {
        Some(PreviewImage::Ready(image)) => trial::image_note(image),
        _ => None,
    };
    let natural = geometry.map(|(natural, ..)| natural);
    let scale = geometry.map(|(.., view)| view.scale);
    div()
        .id("panel-image")
        .debug_selector(|| "panel-image".into())
        .when_some(files.image_focus.as_ref(), |b, focus| b.track_focus(focus))
        .flex()
        .flex_col()
        .gap_2()
        .child(div().relative().child(stage).children(arrows.into_iter().flatten()))
        .children(controls)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_2()
                .text_color(MUTED_FG())
                .when_some(natural, |b, natural| {
                    b.child(message(format!("{} × {} px", natural.width, natural.height), MUTED_FG()).tabular_nums())
                })
                .child(message(format_bytes(size), MUTED_FG()).tabular_nums())
                .when_some(position, |b, position| {
                    b.child(message(position, MUTED_FG()).tabular_nums())
                })
                .when_some(note, |b, note| {
                    b.child(
                        message(note, MUTED_FG())
                            .debug_selector(|| "panel-image-pages".into())
                            .tabular_nums(),
                    )
                })
                .when_some(scale, |b, scale| {
                    b.child(
                        div()
                            .ml_auto()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .id("panel-image-scale")
                                    .tooltip(tooltip::text(i18n::text("files-image-scale")))
                                    .child(message(format!("{}%", (scale * 100.).round()), MUTED_FG()).tabular_nums()),
                            )
                            .child(
                                panel_button("fit-panel-image", true)
                                    .tooltip(tooltip::text(i18n::text("files-image-fit-tip")))
                                    .child(icon("maximize", 14., MUTED_FG()))
                                    .child(i18n::text("files-image-fit"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.dock.update(cx, DockView::fit_panel_image)),
                                    ),
                            ),
                    )
                }),
        )
        .into_any_element()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::HubToClient;
    use gpui::{ScrollDelta, TestAppContext, VisualTestContext, point, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::{bmp, root_for_test};
    use super::*;

    fn listing(path: &str, names: &[&str]) -> HubToClient {
        HubToClient::Dir {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: path.into(),
            dir: Some(DirListing {
                path: path.into(),
                entries: names
                    .iter()
                    .map(|name| DirEntry {
                        name: (*name).into(),
                        kind: "file".into(),
                        size: Some(1),
                        mtime: None,
                        link: false,
                        outside: false,
                    })
                    .collect(),
                truncated: false,
            }),
            error: None,
        }
    }

    fn file(path: &str, text: &str) -> HubToClient {
        HubToClient::File {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: path.into(),
            file: Some(
                serde_json::from_value(serde_json::json!({
                    "path": path, "size": text.len(), "mtime": 0, "writable": true, "hash": "h1", "text": text
                }))
                .unwrap(),
            ),
            error: None,
        }
    }

    #[test]
    fn a_text_is_worked_out_as_it_is_read_and_saved_and_dropped_with_its_file() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.open_file("notes.md".into(), cx);
                root.panel_message(file("notes.md", "\u{feff}# 見出し\r\n\r\n本文\r\n"), cx);
                let shown = root.dock.read(cx).files.shown.as_ref().unwrap();
                assert_eq!(shown.text.as_ref(), "# 見出し\n\n本文\n");
                assert_eq!(shown.line_count, 3);
                assert!(shown.crlf);
                // Worked out once, however often the panel is drawn.
                let text = root.dock.read(cx).files.file.as_ref().unwrap().text.clone().unwrap();
                assert!(std::ptr::eq(shown.markdown(&text), shown.markdown(&text)));
                assert_eq!(shown.markdown(&text), parse("# 見出し\r\n\r\n本文\r\n", Html::Skip));
                assert!(Rc::ptr_eq(&shown.lines(), &shown.lines()));
                let lines = shown.lines();
                assert_eq!(lines.lines, ["# 見出し", "", "本文"]);

                root.edit_panel_file(cx);
                let draft = root.dock.read(cx).files.draft().unwrap();
                assert_eq!(draft.line_count(cx), 3);
                let input = draft.input.clone();
                input.update(cx, |input, cx| input.set_text("1\n2\n3\n4", cx));
                assert_eq!(
                    root.dock.read(cx).files.draft().unwrap().line_count(cx),
                    4,
                    "counted again once edited"
                );

                // The connection lost while it is saved, whether it was is not known: the text written stays.
                let key = root.dock.read(cx).files.key(false).unwrap().clone();
                let save = |root: &Root, request_id: &str, cx: &mut Context<Root>| {
                    root.dock.update(cx, |dock, cx| {
                        let sent = (dock.files.drafts).save(&key, SaveMode::IfUnchanged, request_id, cx);
                        assert!(sent.is_some());
                    });
                };
                save(root, "lost", cx);
                root.panel_file_connection_lost(cx);
                let draft = root.dock.read(cx).files.draft().unwrap();
                assert_eq!(draft.state.error(), Some(&*result_lost()));
                assert_eq!(draft.input.read(cx).text(), "1\n2\n3\n4");

                // Saved, the text written is shown.
                input.update(cx, |input, cx| input.set_text("# 見出し\n", cx));
                save(root, "save", cx);
                let result: CommandResult = serde_json::from_value(serde_json::json!({
                    "ok": true, "written": {"hash": "h2", "size": 14, "mtime": 1}
                }))
                .unwrap();
                root.panel_file_result("save", &result, cx);
                let shown = root.dock.read(cx).files.shown.as_ref().unwrap();
                assert_eq!(shown.text.as_ref(), "# 見出し\n");
                assert_eq!(shown.line_count, 1);
                let text = root.dock.read(cx).files.file.as_ref().unwrap().text.clone().unwrap();
                assert_eq!(text, "\u{feff}# 見出し\r\n");
                assert_eq!(shown.markdown(&text), parse("# 見出し\r\n", Html::Skip));

                root.open_file("other.md".into(), cx);
                assert!(root.dock.read(cx).files.shown.is_none());
                // A file that is not text has none.
                root.panel_message(
                    HubToClient::File {
                        machine: "m1".into(),
                        session_id: "s1".into(),
                        path: "other.md".into(),
                        file: Some(
                            serde_json::from_value(serde_json::json!({
                                "path": "other.md", "size": 1, "mtime": 0, "writable": false
                            }))
                            .unwrap(),
                        ),
                        error: None,
                    },
                    cx,
                );
                assert!(root.dock.read(cx).files.shown.is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // Condition 1 of 4rtofl/Gasho.GPUI#731: the text of a table is edited as any other's.
    #[cfg(feature = "canary")]
    #[test]
    fn a_csv_is_edited_as_its_text_and_is_then_a_table_of_the_text_saved() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        root.update(cx, |root, cx| {
            root.open_file("a.csv".into(), cx);
            root.panel_message(file("a.csv", "a,b\n1,2\n"), cx);
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("file-viewer-cell B2 2").is_some());

        root.update(cx, |root, cx| root.edit_panel_file(cx));
        cx.run_until_parked();
        root.read_with(cx, |root, cx| {
            let draft = root.dock.read(cx).files.draft().expect("the editor is open");
            assert_eq!(draft.input.read(cx).text(), "a,b\n1,2\n");
        });
        for part in ["panel-file-view", "file-source-0"] {
            assert!(cx.debug_bounds(part).is_none(), "{part} while edited");
        }

        root.update(cx, |root, cx| {
            let key = root.dock.read(cx).files.key(false).unwrap().clone();
            root.dock.update(cx, |dock, cx| {
                let input = dock.files.draft().expect("the editor is open").input.clone();
                input.update(cx, |input, cx| input.set_text("a,b\n1,3\n", cx));
                let sent = (dock.files.drafts).save(&key, SaveMode::IfUnchanged, "save", cx);
                assert!(sent.is_some());
            });
            let result = json!({"ok": true, "written": {"hash": "h2", "size": 8, "mtime": 1}});
            root.panel_file_result("save", &serde_json::from_value(result).unwrap(), cx);
            root.finish_discard(&key, false, cx);
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("file-viewer-cell B2 3").is_some());
    }

    #[test]
    fn a_folder_lists_its_folders_first_in_the_order_read() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.open_folder("src".into(), cx);
                let entry = |name: &str, kind: &str| DirEntry {
                    name: name.into(),
                    kind: kind.into(),
                    size: None,
                    mtime: None,
                    link: false,
                    outside: false,
                };
                root.panel_message(
                    HubToClient::Dir {
                        machine: "m1".into(),
                        session_id: "s1".into(),
                        path: "src".into(),
                        dir: Some(DirListing {
                            path: "src".into(),
                            entries: vec![
                                entry("b.rs", "file"),
                                entry("ui", "dir"),
                                entry("a.rs", "file"),
                                entry("link", "symlink"),
                                entry("bin", "dir"),
                            ],
                            truncated: false,
                        }),
                        error: None,
                    },
                    cx,
                );
                let names: Vec<_> = root
                    .dock
                    .read(cx)
                    .files
                    .dir
                    .as_ref()
                    .unwrap()
                    .entries
                    .iter()
                    .map(|e| &e.name)
                    .collect();
                assert_eq!(names, ["ui", "bin", "b.rs", "a.rs", "link"]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn open_path(root: &Root) -> &str {
        match &root.panel {
            SidePanel::File { path } => path,
            _ => panic!("no file is open"),
        }
    }

    /// A gray BMP of `width` × `height`, as gasho-daemon would send one.
    #[test]
    fn an_image_goes_on_to_the_other_images_of_its_folder() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.open_folder("pics".into(), cx);
                root.panel_message(
                    listing("pics", &["a.png", "notes.md", "b.png", "logo.svg", "c.jpg"]),
                    cx,
                );
                // Opened from its folder's list, it keeps the listing.
                root.open_file("pics/a.png".into(), cx);
                assert!(!root.step_panel_image(-1, cx));
                assert!(root.step_panel_image(1, cx));
                assert_eq!(open_path(root), "pics/b.png");
                assert!(root.step_panel_image(1, cx));
                assert_eq!(open_path(root), "pics/c.jpg");
                assert!(!root.step_panel_image(1, cx));
                assert_eq!(open_path(root), "pics/c.jpg");
                assert!(root.step_panel_image(-1, cx));
                assert_eq!(open_path(root), "pics/b.png");

                // Opened by itself, it gets the listing read for it; its folder's alone image goes nowhere.
                root.open_file("solo/only.png".into(), cx);
                root.panel_message(listing("pics", &["a.png", "b.png"]), cx);
                assert!(!root.step_panel_image(1, cx));
                root.panel_message(listing("solo", &["only.png", "readme.md"]), cx);
                assert!(root.dock.read(cx).files.image_nav("solo/only.png").is_none());
                assert!(!root.step_panel_image(1, cx));
                assert!(!root.step_panel_image(-1, cx));
                assert_eq!(open_path(root), "solo/only.png");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// A window 1400 wide on s1 of m1, connected: a Claude Code session with two turns, shown a page at a time, where
    /// `paged`.
    fn panel_window(app: &mut TestAppContext, paged: bool) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let status = if paged { "busy" } else { "idle" };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": status}]
            }]))
            .unwrap();
            if paged {
                let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
                transcript.loaded = true;
                transcript.start = 100;
                transcript.entries = serde_json::from_value(json!(
                    (100..110)
                        .map(|i| json!({"uuid": format!("e{i}"), "role": "user", "blocks": []}))
                        .collect::<Vec<_>>()
                ))
                .unwrap();
                transcript.turns = serde_json::from_value(json!([
                    {"index": 0, "uuid": "e0", "prompt": "最初"},
                    {"index": 105, "uuid": "e105", "prompt": "最新"}
                ]))
                .unwrap();
            }
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        (root, cx)
    }

    /// The image `path` read and drawn in the panel.
    fn show_image(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        let image: FileContent = serde_json::from_value(json!({
            "path": path, "size": 1, "mtime": 0, "writable": true, "image": {"mime": "image/png", "data": "AA=="}
        }))
        .unwrap();
        root.update(cx, |root, cx| {
            root.dock.update(cx, |dock, cx| dock.panel_file_received(image, cx))
        });
        cx.run_until_parked();
    }

    /// The file `path` opened in the panel and read, its `bytes` as gasho-daemon gives them in `field`.
    fn open_bytes(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        path: &str,
        (field, mime, bytes): (&str, &str, &[u8]),
    ) {
        let data = gasho_gpui::attachment::base64_encode(bytes);
        let mut file = json!({"path": path, "size": bytes.len(), "mtime": 0, "writable": true});
        file[field] = json!({"mime": mime, "data": data});
        if field == "otherImage" {
            // As of any file of its size.
            let told = if bytes.len() > 1024 * 1024 {
                "tooLarge"
            } else {
                "binary"
            };
            file[told] = json!(true);
        }
        let file = serde_json::from_value(file).unwrap();
        root.update(cx, |root, cx| {
            root.open_file(path.into(), cx);
            root.panel_file_received(file, cx);
        });
        for _ in 0..2 {
            cx.run_until_parked();
            root.update(cx, |_, cx| cx.notify());
        }
        cx.run_until_parked();
    }

    /// What the panel says in the place of the image it could not draw.
    fn image_error(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, cx| match &root.dock.read(cx).files.image {
            Some(PreviewImage::Failed(error)) => Some(error.clone()),
            _ => None,
        })
    }

    const AVIF: &[u8] = include_bytes!("../../tests/fixtures/images/turned.avif");
    const HEIC: &[u8] = include_bytes!("../../tests/fixtures/images/upright.heic");
    const ICO: &[u8] = include_bytes!("../../tests/fixtures/images/sizes.ico");
    const TIFF: &[u8] = include_bytes!("../../tests/fixtures/images/two-pages.tiff");

    /// 完了の条件 1, 2 and 3 of 4rtofl/Gasho.GPUI#695: each is drawn at its size and zoomed, and a TIFF of two pages
    /// says so.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_draws_an_avif_an_ico_and_a_tiff_to_be_zoomed() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        // Over 1 MB, which gasho-daemon says is too large too, for what does not draw it.
        let large = [TIFF, &[0; 1024 * 1024]].concat();
        for (path, file, natural, pages) in [
            ("a.avif", ("image", "image/avif", AVIF), (32., 48.), false),
            ("b.ico", ("image", "image/x-icon", ICO), (48., 48.), false),
            ("c.tiff", ("otherImage", "image/tiff", TIFF), (24., 16.), true),
            ("d.tiff", ("otherImage", "image/tiff", &large[..]), (24., 16.), true),
        ] {
            open_bytes(&root, cx, path, file);
            let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
                let geometry = root.read_with(cx, |root, cx| root.dock.read(cx).files.image_geometry());
                geometry.unwrap_or_else(|| panic!("{path} is drawn"))
            };
            let (size, stage, view) = shown(&root, cx);
            assert_eq!((size.width, size.height), natural, "{path}");
            root.update(cx, |root, cx| {
                root.dock.update(cx, |dock, cx| {
                    dock.move_panel_image(2., stage.center(), Point::default(), cx);
                });
            });
            assert_eq!(shown(&root, cx).2.scale, view.scale * 2., "{path} is zoomed");
            assert_eq!(cx.debug_bounds("panel-image-pages").is_some(), pages, "{path}");
        }
    }

    /// 完了の条件 6 and 7 of 4rtofl/Gasho.GPUI#695, on this OS (Linux).
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_says_why_it_draws_no_heic_here_and_no_broken_image() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        open_bytes(&root, cx, "a.heic", ("otherImage", "image/heic", HEIC));
        let said = image_error(&root, cx).expect("why");
        assert!(said.contains("この OS では表示できません"), "{said}");
        for (path, (field, mime, bytes)) in [
            ("a.avif", ("image", "image/avif", AVIF)),
            ("b.ico", ("image", "image/x-icon", ICO)),
            ("c.tiff", ("otherImage", "image/tiff", TIFF)),
        ] {
            open_bytes(&root, cx, path, (field, mime, &bytes[..bytes.len() / 5]));
            let said = image_error(&root, cx).unwrap_or_else(|| panic!("{path} is not drawn"));
            assert!(said.starts_with("画像を読めませんでした"), "{path}: {said}");
        }
    }

    /// What Git LFS leaves in the place of a TIFF it did not get is a text, which gasho-daemon gives with it: said not to be
    /// read, as a PNG that is one, with what goes on to the other images still there.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_says_that_a_tiff_that_is_a_text_is_not_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        let text = "version https://git-lfs.github.com/spec/v1\n";
        let data = gasho_gpui::attachment::base64_encode(text.as_bytes());
        let file = json!({
            "path": "pics/b.tiff", "size": text.len(), "mtime": 0, "writable": true, "text": text,
            "otherImage": {"mime": "image/tiff", "data": data}
        });
        root.update(cx, |root, cx| {
            root.open_folder("pics".into(), cx);
            root.panel_message(listing("pics", &["a.png", "b.tiff", "c.png"]), cx);
            root.open_entry("pics/b.tiff", false, cx);
            root.panel_file_received(serde_json::from_value(file).unwrap(), cx);
        });
        for _ in 0..2 {
            cx.run_until_parked();
            root.update(cx, |_, cx| cx.notify());
        }
        cx.run_until_parked();
        let said = image_error(&root, cx).expect("why");
        assert!(said.starts_with("画像を読めませんでした"), "{said}");
        assert!(cx.debug_bounds("panel-image").is_some() && cx.debug_bounds("panel-file-text").is_none());
        assert!(
            root.read_with(cx, |root, cx| root.dock.read(cx).files.shown.is_none()),
            "no lines of it"
        );
        cx.simulate_keystrokes("right");
        assert_eq!(open(&root, cx), "pics/c.png");
    }

    /// A gasho-daemon from before 4rtofl/Gasho.Daemon#377 gives no image of a TIFF: what it says of any other file (that it
    /// is over 1 MB, or no text) is not what is the matter.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_says_that_gasho_daemon_is_too_old_for_a_tiff() {
        let why = |path: &str, size: u64, given: &str| {
            let mut file = json!({"path": path, "size": size, "mtime": 0, "writable": true});
            file[given] = match given {
                "image" | "otherImage" => json!({"mime": "image/tiff", "data": ""}),
                "text" => json!("version"),
                _ => json!(true),
            };
            trial::no_panel_image(path, &serde_json::from_value(file).unwrap())
        };
        for (size, given) in [(900, "binary"), (3 * 1024 * 1024, "tooLarge")] {
            let why = why("c.tiff", size, given).expect("why");
            assert!(why.contains("gasho-daemon は古い"), "{why}");
        }
        assert_eq!(why("c.tiff", 6 * 1024 * 1024, "tooLarge"), None);
        assert_eq!(why("c.tiff", 900, "otherImage"), None);
        assert_eq!(why("c.tiff", 900, "text"), None);
        assert_eq!(why("b.ico", 900, "image"), None);
        assert_eq!(why("a.png", 900, "binary"), None);
        // One this OS (Linux) does not draw whatever gives it.
        let heic = why("d.heic", 900, "binary").expect("why");
        assert!(heic.contains("この OS では表示できません"), "{heic}");

        // All of it is seen in a narrow panel, as wide as its window.
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        cx.simulate_resize(size(px(355.), px(900.)));
        root.update(cx, |root, cx| {
            root.open_file("c.tiff".into(), cx);
            let file = json!({"path": "c.tiff", "size": 900, "mtime": 0, "writable": true, "binary": true});
            root.panel_file_received(serde_json::from_value(file).unwrap(), cx);
        });
        for _ in 0..2 {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let said = cx.debug_bounds("panel-image-said").expect("why, in the panel");
        assert!(said.left() > px(0.) && said.right() < px(355.), "{said:?}");
    }

    /// The same image read again, as it is when the file is opened again: its picture does not go and come back.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_keeps_the_picture_of_a_file_read_again_until_it_changes() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        let changed = [TIFF, &[0]].concat();
        let received = |root: &mut Root, bytes: &[u8], cx: &mut Context<Root>| {
            let data = gasho_gpui::attachment::base64_encode(bytes);
            let file = json!({
                "path": "c.tiff", "size": bytes.len(), "mtime": 0, "writable": true, "binary": true,
                "otherImage": {"mime": "image/tiff", "data": data}
            });
            root.panel_file_received(serde_json::from_value(file).unwrap(), cx);
        };
        let shown = |root: &Root, cx: &App| matches!(root.dock.read(cx).files.image, Some(PreviewImage::Ready(_)));
        root.update(cx, |root, cx| {
            root.open_file("c.tiff".into(), cx);
            received(root, TIFF, cx);
        });
        cx.run_until_parked();
        root.update(cx, |root, cx| {
            assert!(shown(root, cx));
            received(root, TIFF, cx);
            assert!(shown(root, cx), "it stays");
            received(root, &changed, cx);
            assert!(!shown(root, cx), "it is read again");
        });
        cx.run_until_parked();
        assert!(root.read_with(cx, |root, cx| shown(root, cx)));
    }

    /// 完了の条件 8 of 4rtofl/Gasho.GPUI#695: Gasho says what it did of each, whatever gasho-daemon gives.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_draws_no_avif_ico_tiff_nor_heic() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        for (path, file) in [
            ("a.avif", ("image", "image/avif", AVIF)),
            ("b.ico", ("image", "image/x-icon", ICO)),
        ] {
            open_bytes(&root, cx, path, file);
            let said = format!("この画像形式は表示できません（{}）。", file.1);
            assert_eq!(image_error(&root, cx), Some(said), "{path}");
        }
        for (path, file) in [
            ("c.tiff", ("otherImage", "image/tiff", TIFF)),
            ("d.heic", ("otherImage", "image/heic", HEIC)),
        ] {
            open_bytes(&root, cx, path, file);
            let drawn = root.read_with(cx, |root, cx| root.dock.read(cx).files.image.is_some());
            assert!(!drawn, "{path}");
            assert!(cx.debug_bounds("panel-image").is_none(), "{path}");
            let kept = root.read_with(cx, |root, cx| {
                root.dock.read(cx).files.file.as_ref().unwrap().other_image.is_some()
            });
            assert!(!kept, "{path} is not kept, as it is not drawn");
        }
    }

    fn focus_image(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let focus = root
                .read(cx)
                .dock
                .read(cx)
                .files
                .image_focus
                .clone()
                .expect("the image's focus");
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        assert!(cx.update(|window, cx| root.read(cx).panel_image_focused(window, cx)));
    }

    fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        root.read_with(cx, |root, _| open_path(root).to_owned())
    }

    // 4rtofl/Gasho.Epic#466: ← → in the screen's keys (`Root::navigate`) go on to the image before or after, while the
    // image shown has the keys, with no modifier, and nothing over the screen (the palette, a dialog).
    #[test]
    fn the_arrows_go_on_to_the_other_images_only_while_the_image_has_the_keys() {
        use super::super::dialogs::{Dialog, PluginAsk, PluginConfirm};

        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        root.update(cx, |root, cx| {
            root.open_folder("pics".into(), cx);
            root.panel_message(listing("pics", &["a.png", "b.png", "c.png"]), cx);
            root.open_file("pics/a.png".into(), cx);
        });
        show_image(&root, cx, "pics/a.png");

        focus_image(&root, cx);
        cx.simulate_keystrokes("right");
        assert_eq!(open(&root, cx), "pics/b.png");
        show_image(&root, cx, "pics/b.png");

        // With a modifier: not the image's.
        for key in ["shift-right", "ctrl-right", "shift-left"] {
            focus_image(&root, cx);
            cx.simulate_keystrokes(key);
            assert_eq!(open(&root, cx), "pics/b.png", "{key}");
        }

        // The keys elsewhere: not the image's.
        cx.update(|window, cx| {
            let focus = root.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        assert!(!cx.update(|window, cx| root.read(cx).panel_image_focused(window, cx)));
        cx.simulate_keystrokes("right");
        assert_eq!(open(&root, cx), "pics/b.png", "the image does not have the keys");

        // The palette over the screen, though the image has the keys.
        cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
        cx.run_until_parked();
        focus_image(&root, cx);
        cx.simulate_keystrokes("right");
        assert_eq!(open(&root, cx), "pics/b.png", "under the palette");
        root.update(cx, |root, cx| root.close_palette(cx));
        cx.run_until_parked();

        // A dialog over the screen.
        root.update(cx, |root, cx| {
            root.open_dialog(Dialog::Plugin(PluginConfirm::new(PluginAsk::UpdateAll(vec![]))), cx);
        });
        cx.run_until_parked();
        focus_image(&root, cx);
        cx.simulate_keystrokes("left");
        assert_eq!(open(&root, cx), "pics/b.png", "under a dialog");
        root.update(cx, |root, cx| root.close_modal(cx));
        cx.run_until_parked();

        // Back to the image alone: ← goes to the one before.
        focus_image(&root, cx);
        cx.simulate_keystrokes("left");
        assert_eq!(open(&root, cx), "pics/a.png");
    }

    // 4rtofl/Gasho.Epic#758: ← → are the image's while its folder has other images (gasho-web's `aria-keyshortcuts`,
    // which `SessionPages` leaves the keys to): at the first image and the last they go nowhere, and the session's page
    // stays. An image alone in its folder takes no arrows: they flip the pages.
    #[test]
    fn the_arrows_at_the_first_or_last_image_flip_no_page() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, true);
        let page = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2))
        };
        root.update(cx, |root, cx| {
            root.open_folder("pics".into(), cx);
            root.panel_message(listing("pics", &["a.png", "b.png"]), cx);
            root.open_file("pics/a.png".into(), cx);
        });
        show_image(&root, cx, "pics/a.png");
        assert_eq!(page(&root, cx), 1, "the latest page");

        focus_image(&root, cx);
        cx.simulate_keystrokes("left");
        assert_eq!(
            (open(&root, cx), page(&root, cx)),
            ("pics/a.png".into(), 1),
            "at the first"
        );
        cx.simulate_keystrokes("right");
        assert_eq!(open(&root, cx), "pics/b.png");
        show_image(&root, cx, "pics/b.png");
        focus_image(&root, cx);
        cx.simulate_keystrokes("right");
        assert_eq!(
            (open(&root, cx), page(&root, cx)),
            ("pics/b.png".into(), 1),
            "at the last"
        );

        root.update(cx, |root, cx| {
            root.open_file("solo/only.png".into(), cx);
            root.panel_message(listing("solo", &["only.png", "readme.md"]), cx);
        });
        show_image(&root, cx, "solo/only.png");
        focus_image(&root, cx);
        cx.simulate_keystrokes("left");
        assert_eq!(
            (open(&root, cx), page(&root, cx)),
            ("solo/only.png".into(), 0),
            "alone in its folder"
        );
    }

    // gasho-web's `Editor` keeps the Esc pressed in it (an input method cancels a conversion with it) from the panel
    // that would close; pressed elsewhere in the panel beside the conversation, it closes it (`SidePanel`).
    #[test]
    fn esc_in_the_file_s_editor_closes_no_panel() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        root.update(cx, |root, cx| {
            root.open_file("notes.md".into(), cx);
            root.panel_message(file("notes.md", "本文\n"), cx);
            root.edit_panel_file(cx);
        });
        cx.run_until_parked();
        let editor = root.read_with(cx, |root, cx| {
            root.dock
                .read(cx)
                .files
                .draft()
                .expect("the editor")
                .input
                .read(cx)
                .focus_handle(cx)
        });
        cx.update(|window, cx| window.focus(&editor, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(open(&root, cx), "notes.md", "the panel stays");
        assert!(
            root.read_with(cx, |root, cx| root.dock.read(cx).files.draft().is_some()),
            "and its editor"
        );

        let panel = root.read_with(cx, |root, cx| root.dock.read(cx).focus.clone());
        cx.update(|window, cx| window.focus(&panel, cx));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(
            root.read_with(cx, |root, _| root.panel == SidePanel::None),
            "elsewhere in the panel"
        );
    }

    /// The pages of s1 in the window of [`panel_window`], Claude asking for the permission p1 over the message box.
    fn asking_window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = panel_window(app, true);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{
                    "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting",
                    "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}]
                }]
            }]))
            .unwrap();
        });
        cx.run_until_parked();
        assert!(root.read_with(cx, |root, _| root.card_keyed("p1")));
        (root, cx)
    }

    /// Whether an answer to the session's permission requests was asked to be sent (here none can be: no connection).
    fn answered(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.read_with(cx, |root, _| !root.detail_ref().unwrap().answers.is_empty())
    }

    // 4rtofl/Gasho.Epic#1234 (2-1), as gasho-web's `useCardKeys` (`typing`): while a permission's card is there, 1, 2
    // and 3 typed in the file open beside the conversation are written in it, and answer nothing.
    #[gpui::test]
    fn the_permission_card_s_keys_are_written_in_the_file_being_edited(app: &mut TestAppContext) {
        let (root, cx) = asking_window(app);
        root.update(cx, |root, cx| {
            root.open_file("notes.md".into(), cx);
            root.panel_message(file("notes.md", "本文"), cx);
            root.edit_panel_file(cx);
        });
        cx.run_until_parked();
        let editor = root.read_with(cx, |root, cx| {
            root.dock.read(cx).files.draft().expect("the editor").input.clone()
        });
        cx.update(|window, cx| {
            let focus = editor.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        let before = editor.read_with(cx, |input, _| input.text().to_owned());
        cx.simulate_keystrokes("1 2 3");
        assert!(!answered(&root, cx), "nothing is answered");
        let written = editor.read_with(cx, |input, _| input.text().to_owned());
        assert_eq!(written.len(), before.len() + 3);
        assert!(written.contains("123"), "{written:?}");
    }

    // The same in the name of a new file, in the panel of a folder.
    #[gpui::test]
    fn the_permission_card_s_keys_are_written_in_a_new_file_s_name(app: &mut TestAppContext) {
        let (root, cx) = asking_window(app);
        root.update(cx, |root, cx| {
            root.open_folder("src".into(), cx);
            root.panel_message(listing("src", &["a.rs"]), cx);
        });
        cx.update(|window, cx| root.update(cx, |root, cx| root.start_panel_creation(window, cx)));
        cx.run_until_parked();
        cx.simulate_keystrokes("1 2 3");
        assert!(!answered(&root, cx), "nothing is answered");
        let name = root.read_with(cx, |root, cx| {
            let form = root.dock.read(cx).files.create.as_ref().expect("the new file's form");
            form.input.read(cx).text().to_owned()
        });
        assert_eq!(name, "123");
    }

    // With the same file being edited beside the conversation, but no field with the keys, they answer as before.
    #[gpui::test]
    fn the_permission_card_s_keys_answer_while_no_field_has_them(app: &mut TestAppContext) {
        let (root, cx) = asking_window(app);
        let sent = root.update(cx, |root, cx| {
            root.open_file("notes.md".into(), cx);
            root.panel_message(file("notes.md", "本文"), cx);
            root.edit_panel_file(cx);
            super::super::sidebar::heading::tests::connect(root, "permission.answer", cx)
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            let focus = root.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        for (key, decision) in [("1", "allow"), ("2", "always"), ("3", "deny")] {
            cx.simulate_keystrokes(key);
            let answer = sent().unwrap_or_else(|| panic!("{key} answers"));
            assert_eq!(answer["permissionId"], "p1");
            assert_eq!(answer["decision"], decision, "{key}");
            root.update(cx, |root, _| root.detail_mut().unwrap().answers.clear());
        }
        let text = root.read_with(cx, |root, cx| {
            root.dock
                .read(cx)
                .files
                .draft()
                .expect("the editor")
                .input
                .read(cx)
                .text()
                .to_owned()
        });
        assert_eq!(text, "本文", "nothing is written in the file");
    }

    // gasho-web's `moveFileDrafts`: after /clear (s1 goes on as s2), what is written in the session's files goes with it
    // to its new ID, also in those not open; the panel stays on the file it shows (`App.tsx`'s `movedTo`).
    #[test]
    fn a_cleared_session_takes_its_files_being_written_and_its_panel_to_its_new_id() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                for (path, text) in [("other.md", "別の書きかけ"), ("notes.md", "書きかけ")] {
                    root.open_file(path.into(), cx);
                    root.panel_message(file(path, "前の文\n"), cx);
                    root.edit_panel_file(cx);
                    let input = root.dock.read(cx).files.draft().expect("the editor").input.clone();
                    input.update(cx, |input, cx| input.set_text(text, cx));
                }
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = serde_json::from_value(json!([{
                    "id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "s2", "cwd": "/repo", "status": "idle", "managed": true, "previousSessionIds": ["s1"]}
                    ]
                }]))
                .unwrap();

                root.follow_cleared(cx);

                let key_in = |session_id: &str, path: &str| FileKey {
                    machine: "m1".into(),
                    session_id: session_id.into(),
                    path: path.into(),
                };
                let key = |path: &str| key_in("s2", path);
                let text = |draft: Option<Editing<'_>>| draft.map(|draft| draft.input.read(cx).text().to_owned());
                assert_eq!(open_path(root), "notes.md");
                assert!(root.dock.read(cx).files.key(false) == Some(&key("notes.md")));
                assert_eq!(text(root.dock.read(cx).files.draft()).as_deref(), Some("書きかけ"));
                assert_eq!(text(root.dock.read(cx).files.drafts.get(&key("other.md"))).as_deref(), Some("別の書きかけ"));
                for path in ["other.md", "notes.md"] {
                    assert!(root.dock.read(cx).files.drafts.get(&key_in("s1", path)).is_none());
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `NewFileForm`: the file made opens in the editor at once, empty, to be saved over the version made
    // (its hash), before it is read.
    #[test]
    fn a_new_file_opens_empty_in_the_editor_before_it_is_read() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.open_folder("docs".into(), cx);
                let folder = root.dock.read(cx).files.key(true).expect("the folder").clone();
                let new = NewFile {
                    folder,
                    path: "docs/memo.md".into(),
                };
                root.dock
                    .update(cx, |dock, _| dock.files.new_files.insert("make".into(), new));
                let result: CommandResult = serde_json::from_value(json!({
                    "ok": true, "written": {"hash": "h0", "size": 0, "mtime": 1}
                }))
                .unwrap();
                root.panel_file_result("make", &result, cx);

                assert_eq!(open_path(root), "docs/memo.md");
                assert!(root.dock.read(cx).files.file.is_none(), "not read yet");
                let draft = root.dock.read(cx).files.draft().expect("in the editor");
                assert_eq!(draft.input.read(cx).text(), "");
                let read = |hash: &str| -> FileContent {
                    let file = json!({"path": "docs/memo.md", "size": 0, "mtime": 1, "writable": true, "hash": hash});
                    serde_json::from_value(file).unwrap()
                };
                assert_eq!(draft.state.conflict(Some(&read("h0"))), None, "the version made");
                assert_eq!(draft.state.conflict(Some(&read("h1"))), Some(Conflict::Changed));
                assert!(!draft.state.unsaved());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `FolderPanel`: the form closed without making a file, by キャンセル or by Esc, gives the focus back to
    // 「新しいファイル」, which opened it.
    #[test]
    fn the_new_file_form_closed_gives_its_button_the_focus() {
        for by_key in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx) = panel_window(&mut app, false);
            root.update(cx, |root, cx| root.open_folder("docs".into(), cx));
            cx.run_until_parked();
            cx.update(|window, cx| root.update(cx, |root, cx| root.start_panel_creation(window, cx)));
            cx.run_until_parked();
            if by_key {
                cx.simulate_keystrokes("escape");
            } else {
                let cancel = cx.debug_bounds("cancel-file-create").expect("キャンセル");
                cx.simulate_click(cancel.center(), gpui::Modifiers::none());
            }
            cx.run_until_parked();
            assert!(
                root.read_with(cx, |root, cx| root.dock.read(cx).files.create.is_none()),
                "closed"
            );
            assert_eq!(open_folder_path(&root, cx), "docs", "the panel stays");
            let button = root.read_with(cx, |root, cx| {
                root.dock
                    .read(cx)
                    .files
                    .new_file_focus
                    .clone()
                    .expect("the button's focus")
            });
            assert!(cx.update(|window, _| button.is_focused(window)), "by key: {by_key}");
        }
    }

    // gasho-web's `NewFileForm`: キャンセル and 作る are its dialogs' `BUTTON_SECONDARY` and `BUTTON_PRIMARY`, 36px high
    // (`h-9`), 14px at their sides.
    #[test]
    fn the_new_file_form_s_buttons_are_gasho_web_s_dialog_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        root.update(cx, |root, cx| root.open_folder("docs".into(), cx));
        cx.run_until_parked();
        cx.update(|window, cx| root.update(cx, |root, cx| root.start_panel_creation(window, cx)));
        cx.run_until_parked();
        for name in ["cancel-file-create", "submit-file-create"] {
            let button = cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"));
            assert_eq!(button.size.height, px(36.), "{name}");
        }
    }

    // gasho-web's `Breadcrumbs`: a name longer than the panel goes on to the next line (`break-all`), inside the panel.
    #[test]
    fn a_name_longer_than_the_panel_wraps_in_the_breadcrumbs() {
        let mut app = TestAppContext::single();
        let (root, cx) = panel_window(&mut app, false);
        let name = format!("{}.md", "a-long-name-".repeat(20));
        root.update(cx, |root, cx| {
            root.open_file(format!("{name}/{name}"), cx);
            root.panel_message(file(&format!("{name}/{name}"), "本文\n"), cx);
        });
        cx.run_until_parked();
        let panel = cx.debug_bounds("panel-heading").expect("the panel's heading");
        for crumb in ["files-crumb-1", "files-crumb-file"] {
            let crumb = cx.debug_bounds(crumb).unwrap_or_else(|| panic!("{crumb} is drawn"));
            assert!(
                crumb.left() >= panel.left() && crumb.right() <= panel.right(),
                "{crumb:?} in {panel:?}"
            );
            // All of it, on lines of 20px in `py-0.5`: one line holds no more characters than the panel is wide by 5px
            // each, the narrowest the test's font could be.
            let lines = (f32::from(crumb.size.height) - 4.) / 20.;
            assert!(
                lines >= (name.len() as f32 * 5. / f32::from(panel.size.width)).ceil() && lines >= 2.,
                "{crumb:?}"
            );
        }
    }

    fn open_folder_path(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        root.read_with(cx, |root, _| match &root.panel {
            SidePanel::Folder { path } => path.clone(),
            _ => panic!("no folder is open"),
        })
    }

    // gasho-web's `EntryRow`: a file's size, and when it was changed only where the panel has 20rem inside its padding
    // (`hidden @xs:inline`).
    #[test]
    fn a_file_s_time_shows_beside_its_size_only_in_a_panel_wide_enough() {
        let now = 1_000_000_000.;
        let entry = DirEntry {
            name: "a.md".into(),
            kind: "file".into(),
            size: Some(2048),
            mtime: Some(now - 120_000.),
            link: false,
            outside: false,
        };
        let size = format_bytes(2048);
        let both = format!("{size} · {}", relative_time(now - 120_000., now));
        assert_eq!(entry_facts(&entry, now, shows_times(352., 0.)), Some(both.clone()));
        assert_eq!(entry_facts(&entry, now, shows_times(351., 0.)), Some(size.clone()));
        // Beside the panel's scrollbar: its body is 6px narrower.
        assert_eq!(entry_facts(&entry, now, shows_times(358., 6.)), Some(both));
        assert_eq!(entry_facts(&entry, now, shows_times(357., 6.)), Some(size));
        let folder = DirEntry {
            kind: "dir".into(),
            ..entry
        };
        assert_eq!(entry_facts(&folder, now, true), None);
    }

    // gasho-web's container query on the panel's body, which gives up the scrollbar's 6px while it overflows: in a
    // panel 355 wide, a file's row says when it was changed while the folder fits, and not once it overflows.
    #[test]
    fn a_file_s_time_goes_once_the_panel_s_scrollbar_takes_its_room() {
        let mut widths = vec![];
        for count in [3, 80] {
            let mut app = TestAppContext::single();
            let (root, cx) = panel_window(&mut app, false);
            // Narrow: the panel in the conversation's place, as wide as the window.
            cx.simulate_resize(size(px(355.), px(900.)));
            let names: Vec<String> = (0..count).map(|i| format!("f{i:02}.md")).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let mut listed = listing("docs", &names);
            if let HubToClient::Dir { dir: Some(dir), .. } = &mut listed {
                for entry in &mut dir.entries {
                    entry.mtime = Some(now_ms() - 120_000.);
                }
            }
            root.update(cx, |root, cx| {
                root.open_folder("docs".into(), cx);
                root.panel_message(listed, cx);
            });
            // Drawn again as it finds whether it overflows, and again as its rows find their room.
            for _ in 0..3 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let content = cx.debug_bounds("panel-content").expect("the panel's body");
            assert_eq!(content.size.width, px(355.), "{count} files");
            let facts = cx
                .debug_bounds("file-facts/docs/f00.md")
                .expect("the first file's size");
            widths.push(facts.size.width);
        }
        assert!(
            widths[0] > widths[1],
            "its time beside its size only while the folder fits: {widths:?}"
        );
    }

    // gasho-web's `Missing` of the files (`FolderPanel`, `FilePanel`): for a session not found, the panel keeps its
    // title without its buttons, and says why in place of its files, as the graph does. As gasho-web draws the panels
    // apart from the session, the panel stays beside the page of the session not shown (`SessionNotShown`) in a wide
    // window, and in its place in a narrow one.
    #[test]
    fn the_files_of_a_session_not_found_say_why_under_their_title_only() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list =
                serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": []}]))
                    .unwrap();
            live.machines.received = true;
            root
        });
        for (width, panel) in [
            (1400., SidePanel::Folder { path: "docs".into() }),
            (600., SidePanel::Folder { path: "docs".into() }),
            (
                1400.,
                SidePanel::File {
                    path: "docs/a.md".into(),
                },
            ),
            (
                600.,
                SidePanel::File {
                    path: "docs/a.md".into(),
                },
            ),
        ] {
            cx.simulate_resize(size(px(width), px(900.)));
            root.update(cx, |root, cx| {
                root.open_panel(panel.clone(), cx);
                cx.notify();
            });
            cx.run_until_parked();
            let at = format!("{panel:?} in a window {width} wide");
            assert!(cx.debug_bounds("panel-not-found").is_some(), "{at}");
            assert!(cx.debug_bounds("reload-files-panel").is_none(), "no buttons: {at}");
            assert!(cx.debug_bounds("folder-list").is_none(), "{at}");
            let page = cx.debug_bounds("session-missing").is_some();
            assert_eq!(
                page,
                width > 1000.,
                "the page beside it, or the panel in its place: {at}"
            );
        }
    }

    // gasho-web's scrollbar on the panel's body (`::-webkit-scrollbar`): what it shows gives up the bar's 6px only while
    // it overflows.
    #[test]
    fn the_panel_s_contents_give_up_the_bar_s_6px_only_while_they_overflow() {
        for (count, gutter) in [(3, 0.), (80, 6.)] {
            let mut app = TestAppContext::single();
            let (root, cx) = panel_window(&mut app, false);
            let names: Vec<String> = (0..count).map(|i| format!("f{i:02}.md")).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            root.update(cx, |root, cx| {
                root.open_folder("docs".into(), cx);
                root.panel_message(listing("docs", &names), cx);
            });
            // Drawn once more, as it finds whether it overflows.
            for _ in 0..2 {
                root.update(cx, |_, cx| {
                    cx.notify();
                });
                cx.run_until_parked();
            }
            let content = cx.debug_bounds("panel-content").expect("the panel's body");
            let list = cx.debug_bounds("folder-list").expect("the folder's list");
            // `px-4` on each side, and the bar's room.
            assert_eq!(list.size.width, content.size.width - px(32. + gutter), "{count} files");
        }
    }

    #[test]
    fn the_wheel_zooms_a_drag_moves_and_fitting_shows_the_whole_image() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.open_file("pics/a.bmp".into(), cx);
                let image = gpui::Image::from_bytes(ImageFormat::Bmp, bmp(80, 60))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                let dock = root.dock.clone();
                dock.update(cx, |dock, cx| {
                    dock.files.image = Some(PreviewImage::Ready(image));
                    dock.measure_panel_image(Bounds::new(point(px(100.), px(50.)), size(px(40.), px(30.))), cx);
                    let view = |dock: &DockView| dock.files.image_geometry().unwrap().2;
                    let fitted = View {
                        scale: 0.5,
                        x: 0.,
                        y: 0.,
                    };
                    assert_eq!(view(dock), fitted);

                    // Turned up hard over the stage's middle, the image is twice as large about that point.
                    dock.zoom_panel_image(
                        &ScrollEvent {
                            position: point(px(120.), px(65.)),
                            delta: ScrollDelta::Lines(point(0., 30.)),
                            ..Default::default()
                        },
                        cx,
                    );
                    assert_eq!(
                        view(dock),
                        View {
                            scale: 1.,
                            x: -20.,
                            y: -15.
                        }
                    );

                    let to = |x: f32, y: f32| MouseMoveEvent {
                        position: point(px(x), px(y)),
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Default::default(),
                    };
                    dock.files.image_drag = Some(point(px(120.), px(65.)));
                    dock.drag_panel_image(&to(130., 60.), cx);
                    assert_eq!(
                        view(dock),
                        View {
                            scale: 1.,
                            x: -10.,
                            y: -20.
                        }
                    );
                    // Dragged past its edge, it stops there.
                    dock.drag_panel_image(&to(200., 60.), cx);
                    assert_eq!(view(dock).x, 0.);
                    dock.stop_panel_image_drag(cx);
                    assert!(dock.files.image_drag.is_none());

                    dock.fit_panel_image(cx);
                    assert_eq!(view(dock), fitted);

                    // The next image is shown whole.
                    dock.zoom_panel_image(
                        &ScrollEvent {
                            position: point(px(120.), px(65.)),
                            delta: ScrollDelta::Lines(point(0., 3.)),
                            ..Default::default()
                        },
                        cx,
                    );
                    assert!(dock.files.image_view.is_some());
                });
                root.open_file("pics/b.bmp".into(), cx);
                assert!(root.dock.read(cx).files.image_view.is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
