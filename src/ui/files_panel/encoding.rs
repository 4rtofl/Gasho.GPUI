// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The encoding a file of the panel is read in (the trial feature text-encoding, 4rtofl/Gasho.Epic#1273, Gasho Canary's
//! alone): gasho-daemon is asked to tell a text's own. One that is not UTF-8 has its name in the file's line, where
//! another is picked for the file to be read in, and is only looked at: a save writes UTF-8.

use std::{cell::OnceCell, collections::HashMap, rc::Rc};

use gpui::{AnyElement, App, Context, FocusHandle, Window, div, prelude::*, px};

use super::super::select::{OnPick, Select, SelectOption};
use super::super::theme::{AMBER_400, rgb};
use super::super::{Live, Root, Screen, tooltip};
use super::{FileKey, Files, is_previewed_image};

/// What `file.get` asks for (`encoding`), and what the field calls it.
const CHOICES: [(&str, &str); 6] = [
    ("auto", "自動"),
    (UTF_8, UTF_8),
    ("Shift_JIS", "Shift_JIS"),
    ("EUC-JP", "EUC-JP"),
    ("UTF-16LE", "UTF-16LE"),
    ("UTF-16BE", "UTF-16BE"),
];
const AUTO: usize = 0;
const UTF_8: &str = "UTF-8";

const FIELD_WIDTH: f32 = 108.;

#[derive(Default)]
pub(in crate::ui) struct Encodings {
    /// The one of [`CHOICES`] picked for a file, kept while the app runs.
    picked: HashMap<FileKey, usize>,
    focus: OnceCell<FocusHandle>,
}

impl Files {
    fn picked_encoding(&self) -> Option<usize> {
        self.encodings.picked.get(self.key(false)?).copied()
    }

    /// The one of [`CHOICES`] in the field: what the text shown was read in, or the one picked while the file is read
    /// in it and when it was no text in it.
    fn shown_encoding(&self) -> usize {
        let picked = self.picked_encoding();
        let read = self
            .file
            .as_ref()
            .and_then(|file| file.encoding.as_deref())
            .and_then(|read| CHOICES.iter().position(|(name, _)| *name == read));
        let shown = if self.loading { picked.or(read) } else { read.or(picked) };
        shown.unwrap_or(AUTO)
    }
}

impl Root {
    fn pick_file_encoding(&mut self, choice: usize, cx: &mut Context<Self>) {
        let Some(key) = self.files.key(false).cloned() else {
            return;
        };
        self.files.encodings.picked.insert(key, choice);
        self.files.pick.ends = None;
        self.reload_panel(cx);
    }
}

/// Whether the working server of the session open has a gasho-daemon that reads a file in the encoding asked for.
pub(in crate::ui) fn taken(live: &Live) -> bool {
    live.open_session()
        .is_some_and(|(machine, _)| machine.can_read_file_encodings)
}

/// The encoding the file open in the panel is asked for in; none on a working server whose gasho-daemon takes none.
pub(in crate::ui) fn asked(root: &Root) -> Option<String> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let choice = root.files.picked_encoding().unwrap_or(AUTO);
    taken(live).then(|| CHOICES[choice].0.to_owned())
}

/// Whether the text shown is not UTF-8.
pub(in crate::ui) fn view_only(files: &Files) -> bool {
    let Some(file) = files.file.as_ref().filter(|file| file.text.is_some()) else {
        return false;
    };
    match file.encoding.as_deref() {
        None => false,
        // Picked for a file in another encoding, which gasho-daemon tells by its not being writable.
        Some(UTF_8) => !file.writable && files.picked_encoding().is_some(),
        Some(_) => true,
    }
}

/// What the file's line has of its encoding: the field (`offered`: the working server reads in the one picked), and
/// 「見るだけ」. Nothing for a UTF-8 text no encoding was picked for.
pub(in crate::ui) fn in_line(files: &Files, offered: bool, online: bool, cx: &Context<Root>) -> Vec<AnyElement> {
    let Some(file) = files.file.as_ref().filter(|_| files.draft().is_none()) else {
        return Vec::new();
    };
    let not_utf_8 = file.binary || file.encoding.as_deref().is_some_and(|read| read != UTF_8);
    let field = (offered
        && (not_utf_8 || files.picked_encoding().is_some())
        && !file.too_large
        && !is_previewed_image(&file.path))
    .then(|| {
        let focus = files.encodings.focus.get_or_init(|| cx.focus_handle()).clone();
        let options = CHOICES.iter().map(|(_, label)| SelectOption::new(*label)).collect();
        let pick = (online && !files.loading).then(|| {
            let listener = cx.listener(|root, &choice: &usize, _, cx| root.pick_file_encoding(choice, cx));
            Rc::new(move |choice, window: &mut Window, cx: &mut App| listener(&choice, window, cx)) as OnPick
        });
        div()
            .id("file-encoding-box")
            .flex_none()
            .w(px(FIELD_WIDTH))
            .tooltip(tooltip::text("ファイルを読む文字コード"))
            .child(Select::new("file-encoding", focus, options, Some(files.shown_encoding()), pick).small())
            .into_any_element()
    });
    let only = view_only(files).then(|| {
        div()
            .id("file-view-only")
            .debug_selector(|| "file-view-only".into())
            .tooltip(tooltip::text("UTF-8 のファイルではないので、編集できません"))
            .text_color(rgb(AMBER_400))
            .child("見るだけ")
            .into_any_element()
    });
    field.into_iter().chain(only).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
