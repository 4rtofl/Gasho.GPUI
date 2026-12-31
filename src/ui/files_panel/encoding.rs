// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The encoding a file of the panel is read in (the trial feature text-encoding, 4rtofl/Gasho.Epic#1273, Gasho Canary's
//! alone): gasho-daemon is asked to tell a text's own. One that is not UTF-8 has its name in the file's line, where
//! another is picked for the file to be read in, and is only looked at: a save writes UTF-8.

use std::{borrow::Cow, collections::HashMap, rc::Rc};

use gasho_gpui::{file_router::FileSource, i18n, state::FileContent};
use gpui::{AnyElement, App, Context, KeyDownEvent, SharedString, Window, div, prelude::*, px};

use super::super::file_reads::Reader;
use super::super::select::{OnPick, Select, SelectOption};
use super::super::theme::{AMBER_400, rgb};
use super::super::{Live, Root, Screen, SidePanel, tooltip};
use super::{FileKey, Files, TextPicks, is_previewed_image, move_kept};

/// What `file.get` asks for (`encoding`).
const CHOICES: [&str; 6] = ["auto", UTF_8, "Shift_JIS", "EUC-JP", "UTF-16LE", "UTF-16BE"];
const AUTO: usize = 0;
const UTF_8: &str = "UTF-8";

const FIELD: &str = "file-encoding";
const FIELD_WIDTH: f32 = 108.;

/// The longest line, in bytes, of a text read in UTF-16 without a byte order mark that is shown. A text in another
/// encoding read so has no line breaks: the one line it is would hold the window up for seconds as it is laid out.
const MAX_UTF_16_LINE: usize = 60_000;

/// What the field calls the one of [`CHOICES`] at `choice`.
fn label(choice: usize) -> Cow<'static, str> {
    if choice == AUTO {
        i18n::text("files-encoding-auto")
    } else {
        CHOICES[choice].into()
    }
}

#[derive(Default)]
pub(in crate::ui) struct Encodings {
    /// The one of [`CHOICES`] picked for a file, kept while the app runs.
    picked: HashMap<FileKey, usize>,
}

impl Files {
    fn picked_encoding(&self) -> Option<usize> {
        self.encodings.picked.get(self.key(false)?).copied()
    }

    /// The one of [`CHOICES`] in the field: what the text shown was read in, or the one picked while the file is read
    /// in it, when that failed and when it was no text in it.
    fn shown_encoding(&self) -> usize {
        let picked = self.picked_encoding();
        let read = self
            .file
            .as_ref()
            .and_then(|file| file.encoding.as_deref())
            .and_then(|read| CHOICES.iter().position(|name| *name == read));
        let shown = if self.loading || self.error.is_some() {
            picked.or(read)
        } else {
            read.or(picked)
        };
        shown.unwrap_or(AUTO)
    }
}

impl Root {
    fn pick_file_encoding(&mut self, choice: usize, cx: &mut Context<Self>) {
        let Some(key) = self.dock.read(cx).files.key(false).cloned() else {
            return;
        };
        self.dock
            .update(cx, |dock, _| dock.files.encodings.picked.insert(key, choice));
        read_as_asked(self, cx);
    }
}

/// Reads the file open in the encoding it is to be asked for in by now, also while it is being read in another, whose
/// answer is then let go.
fn read_as_asked(root: &mut Root, cx: &mut Context<Root>) {
    let files = &root.dock.read(cx).files;
    let (true, Some(key)) = (files.loading, files.key(false).cloned()) else {
        return root.reload_panel(cx);
    };
    let encoding = asked(root, cx);
    // It is on its way already: nothing is sent now that could fail.
    root.read_source(FileSource::File(key), encoding.as_deref(), Reader::Panel)
        .ok();
    root.panel_shows(cx);
}

/// Whether the working server of the session open has a gasho-daemon that reads a file in the encoding asked for; one
/// just back may say so before it lists the session.
pub(in crate::ui) fn taken(live: &Live) -> bool {
    live.detail.as_ref().is_some_and(|detail| {
        let mut machines = live.machines.list.iter();
        machines.any(|machine| machine.id == detail.transcript().machine && machine.can_read_file_encodings)
    })
}

/// The encoding the file open in the panel is asked for in; none on a working server whose gasho-daemon takes none.
pub(in crate::ui) fn asked(root: &Root, cx: &App) -> Option<String> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let files = &root.dock.read(cx).files;
    let choice = files.picked_encoding().unwrap_or(AUTO);
    taken(live).then(|| CHOICES[choice].to_owned())
}

/// The encoding an image of a reply, the file at `key`, is asked for in, as the panel, with the same file open, takes the
/// answer too. While the panel reads it, any will do: it is read in the one picked.
pub(in crate::ui) fn of_reply_file(root: &Root, key: &FileKey, cx: &App) -> Option<String> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let files = &root.dock.read(cx).files;
    let read_by_panel = files.loading && files.key(false) == Some(key);
    (!read_by_panel && taken(live)).then(|| CHOICES[AUTO].to_owned())
}

/// Whether the file open is not to be read yet as its working server comes back: gasho-hub, just started, tells that it
/// is back before what its gasho-daemon can do, and the text shown would be read in no encoding, as no text.
pub(in crate::ui) fn awaited(root: &Root, cx: &App) -> bool {
    let read_in_one = (root.dock.read(cx).files.file.as_ref()).is_some_and(|file| file.encoding.is_some());
    matches!(root.panel, SidePanel::File { .. })
        && read_in_one
        && matches!(&root.screen, Screen::Connected(live) if !taken(live))
}

/// Reads the file open again as its working server says that its gasho-daemon takes an encoding: at once, or once a read
/// in none is answered.
pub(in crate::ui) fn told(root: &mut Root, cx: &mut Context<Root>) {
    // An image is read the same in any.
    if !matches!(&root.panel, SidePanel::File { path } if !is_previewed_image(path)) {
        return;
    }
    read_as_asked(root, cx);
}

/// Whether the panel does not show the answer that came for the file open. What is picked of the text shown goes as one
/// read in another encoding takes its place.
pub(in crate::ui) fn passed_over(root: &mut Root, file: Option<&FileContent>, cx: &mut Context<Root>) -> bool {
    let read = file.and_then(|file| file.encoding.as_deref());
    let files = &root.dock.read(cx).files;
    let picked = files.picked_encoding().filter(|&choice| choice != AUTO);
    if let (Some(read), Some(picked)) = (read, picked)
        && read != CHOICES[picked]
    {
        // An image of a reply that is the same file ([`of_reply_file`]).
        return true;
    }
    let shown = files.file.as_ref().and_then(|file| file.encoding.as_deref());
    if file.is_some() && read != shown {
        root.dock.update(cx, |dock, _| {
            dock.files.pick.ends = None;
            dock.files.picks = TextPicks::default();
        });
    }
    false
}

/// Moves the encodings picked for the files of the session `from` of `machine` to its new ID `to`.
pub(in crate::ui) fn move_picked(files: &mut Files, machine: &str, from: &str, to: &str) {
    move_kept(&mut files.encodings.picked, machine, from, to);
}

/// Forgets the encoding picked for the file at `path`, which was made anew: one read in another than UTF-8 is not saved.
pub(in crate::ui) fn forget(files: &mut Files, machine: &str, session_id: &str, path: &str) {
    files.encodings.picked.remove(&FileKey {
        machine: machine.to_owned(),
        session_id: session_id.to_owned(),
        path: path.to_owned(),
    });
}

/// Whether the field has the focus: in a narrow window too, where the panel around it takes none.
pub(in crate::ui) fn focused(root: &Root, window: &Window, cx: &App) -> bool {
    matches!(root.panel, SidePanel::File { .. }) && root.dock.read(cx).files.stops.get(FIELD, cx).is_focused(window)
}

/// Whether the text shown is not UTF-8.
pub(in crate::ui) fn view_only(files: &Files) -> bool {
    let Some(file) = &files.file else {
        return false;
    };
    match (file.encoding.as_deref(), &file.text) {
        // Picked for a file in another encoding, whose bytes that are no UTF-8 are replaced.
        (Some(UTF_8), Some(text)) => {
            files.picked_encoding().is_some() && !file.writable && text.contains(char::REPLACEMENT_CHARACTER)
        }
        (read, text) => read.is_some() && text.is_some(),
    }
}

/// Why the file is not shown, where its line has the field (`offered`: the working server reads in the encoding picked):
/// nothing yet of the one picked last, while the file is read in it.
pub(in crate::ui) fn unshown(files: &Files, offered: bool) -> Option<Cow<'static, str>> {
    let file = files.file.as_ref()?;
    let why = if let (Some(text), Some(shown)) = (&file.text, &files.shown) {
        let unmarked =
            (file.encoding.as_deref()).is_some_and(|read| read.starts_with("UTF-16")) && !text.starts_with('\u{feff}');
        (unmarked && shown.lines().lines.iter().any(|line| line.len() > MAX_UTF_16_LINE))
            .then_some("files-line-too-long")
    } else {
        offered.then_some("files-not-text-in-encoding")
    };
    why.map(|why| i18n::text(if files.loading { "files-loading" } else { why }))
}

/// What the file's line has of its encoding: the field (`offered`: the working server reads in the one picked), which
/// stays while the working server is yet to say so again ([`awaited`]), and that it is only looked at, alone while the
/// file is edited. Nothing for a UTF-8 text no encoding was picked for.
pub(in crate::ui) fn in_line(files: &Files, offered: bool, online: bool, cx: &Context<Root>) -> Vec<AnyElement> {
    let Some(file) = &files.file else {
        return Vec::new();
    };
    let not_utf_8 = file.binary || file.encoding.as_deref().is_some_and(|read| read != UTF_8);
    let field = ((offered || file.encoding.is_some())
        && files.draft().is_none()
        && (not_utf_8 || files.picked_encoding().is_some())
        && !file.too_large
        && !is_previewed_image(&file.path))
    .then(|| {
        let stop = files.stops.stop_in(FIELD, &files.scroll, cx);
        let options = (0..CHOICES.len())
            .map(|choice| SelectOption::new(label(choice)))
            .collect();
        let pick = (offered && online).then(|| {
            let listener = cx.listener(|root, &choice: &usize, _, cx| root.pick_file_encoding(choice, cx));
            Rc::new(move |choice, window: &mut Window, cx: &mut App| listener(&choice, window, cx)) as OnPick
        });
        // The field keeps a list left open by its id: each file has its own, for the list not to be open in another file.
        let file = files
            .key(false)
            .map(|key| [&*key.machine, &*key.session_id, &*key.path].join("\n"));
        let id = format!("file-encoding-box {}", file.unwrap_or_default());
        stop.drawn(div().id(id))
            .flex_none()
            .w(px(FIELD_WIDTH))
            // The field keeps the keys as the wheel scrolls it away: those it takes bring it back into view first.
            .capture_key_down(cx.listener(|root, event: &KeyDownEvent, window, cx| {
                let (key, m) = (event.keystroke.key.as_str(), event.keystroke.modifiers);
                let own = matches!(key, "enter" | "space" | "up" | "down" | "home" | "end");
                if own && !(m.control || m.platform || m.shift) {
                    root.reveal_focused(window, cx);
                    cx.notify();
                }
            }))
            // As in a browser's `select`, ← → turn none of the conversation's pages.
            .on_key_down(|event, _, cx| {
                if matches!(event.keystroke.key.as_str(), "left" | "right") && !event.keystroke.modifiers.modified() {
                    cx.stop_propagation();
                }
            })
            .child(Select::new(FIELD, stop.focus.clone(), options, Some(files.shown_encoding()), pick).small())
            .into_any_element()
    });
    let only = view_only(files).then(|| {
        div()
            .id("file-view-only")
            .debug_selector(|| "file-view-only".into())
            .tooltip(tooltip::text(i18n::text("files-view-only-tip")))
            .text_color(rgb(AMBER_400))
            .child(SharedString::from(i18n::text("files-view-only")))
            .into_any_element()
    });
    field.into_iter().chain(only).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
