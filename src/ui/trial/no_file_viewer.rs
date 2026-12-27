// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No file-viewer: in Gasho, and in Gasho Canary on the web, where the app can start no process to read a file with.

use gasho_gpui::state::TranscriptBlock;
use gpui::{
    AnyElement, App, Canvas, Context, Entity, InteractiveElement, IntoElement, Keystroke, Pixels, ScrollHandle, Size,
    Window,
};

use super::super::tab_stops::Stop;
use super::super::{Detail, Root};
use super::OpenFile;

/// Only an image opens over the whole window: the chip of another file does what it did…
pub(in crate::ui) fn opens_file(_path: &str, _name: &str) -> Option<OpenFile> {
    None
}

pub(in crate::ui) fn viewing_file(_: &Detail) -> bool {
    false
}

pub(in crate::ui) fn file_text_focused(_: &Detail, _: &Window) -> bool {
    false
}

pub(in crate::ui) fn viewed_file_key(_: &mut Root, _: &Keystroke, _: &Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn picked_of_viewed_file(_: &Root) -> Option<String> {
    None
}

#[cfg(not(target_family = "wasm"))]
pub(in crate::ui) fn told_of_file(_: &mut Detail, _path: &str) {}

pub(in crate::ui) fn close_file(_: &mut Detail) {}

pub(in crate::ui) fn leave_full_screen(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn takes_full_screen(_: &Root) -> bool {
    false
}

/// …a video Claude sent is listed with the other files…
pub(in crate::ui) fn read_covers(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn forget_failed_covers(_: &mut Detail) {}

pub(in crate::ui) fn read_videos<'a>(_: &'a Detail, _: &'a TranscriptBlock) -> impl Iterator<Item = &'a str> {
    std::iter::empty()
}

pub(in crate::ui) fn forget_cover(_: &mut Detail, _path: &str) {}

pub(in crate::ui) fn video_card(
    _: &Detail,
    _id: &str,
    _path: &str,
    _height: f32,
    _scale: f32,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn hold_under_videos(_: &Detail, _: Option<String>, _: &ScrollHandle) -> Option<Canvas<()>> {
    None
}

pub(in crate::ui) fn place_videos<E: IntoElement>(_: &Detail, _key: &str, files: E) -> E {
    files
}

pub(in crate::ui) fn file_viewer(
    _: &Root,
    _online: bool,
    _window: Size<Pixels>,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn watch_buttons(_: &Entity<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn watch_keys<E: InteractiveElement>(shell: E, _: &Entity<Root>, _: &Window) -> E {
    shell
}

/// …and the file panel says why it does not show one, and no more.
pub(in crate::ui) fn panel_file_asked(_: &mut Root, _path: &str, _: &App) {}

pub(in crate::ui) fn panel_file_read_again(_: &mut Root) {}

pub(in crate::ui) fn panel_file_read(_: &mut Root, _path: &str, _shown: bool, _: &mut Context<Root>) {}

pub(in crate::ui) fn panel_file_button(_: &Detail, _path: &str, _: &Stop, _: &Context<Root>) -> Option<AnyElement> {
    None
}
