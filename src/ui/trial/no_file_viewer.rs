// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No file-viewer: in Gasho, and in Gasho Canary on the web and on Android, where the app can start no process to read a
//! file with.

use gasho_gpui::markdown::Block;
use gasho_gpui::state::TranscriptBlock;
use gpui::{
    AnyElement, App, Canvas, Context, Entity, FocusHandle, InteractiveElement, Keystroke, Pixels, ScrollHandle,
    SharedString, Size, WeakEntity, Window,
};

use super::super::dock_panel::DockView;
use super::super::input::TextInput;
use super::super::markdown_view::{Fence, Md, Session};
use super::super::tab_stops::{Stop, Stops};
use super::super::{Detail, Root};
use super::OpenFile;

/// Only an image opens over the whole window: the chip of another file does what it did…
pub(in crate::ui) fn opens_file(_path: &str, _name: &str) -> Option<OpenFile> {
    None
}

pub(in crate::ui) fn viewing_file(_: &Detail) -> bool {
    false
}

pub(in crate::ui) fn viewing_mail(_: &Detail) -> bool {
    false
}

pub(in crate::ui) fn file_text_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn file_field<'a>(_: &'a Root, _: &'a App) -> Option<&'a Entity<TextInput>> {
    None
}

pub(in crate::ui) fn viewed_file_key(_: &mut Root, _: &Keystroke, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn picked_of_viewed_file(_: &Root, _: &App) -> Option<String> {
    None
}

#[cfg(not(target_family = "wasm"))]
pub(in crate::ui) fn told_of_file(_: &mut Detail, _path: &str) {}

pub(in crate::ui) fn close_file(_: &mut Detail) {}

pub(in crate::ui) fn show_viewed_source(_: &mut Root, _source: bool, _: &mut Context<Root>) {}

pub(in crate::ui) fn back_in_file(_: &mut Detail) -> Option<FocusHandle> {
    None
}

pub(in crate::ui) fn leave_full_screen(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn takes_full_screen(_: &Root, _: &App) -> bool {
    false
}

pub(in crate::ui) fn video_has_window() -> bool {
    false
}

/// …a video Claude sent is listed with the other files…
pub(in crate::ui) fn read_covers(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn forget_failed_covers(_: &mut Detail) {}

pub(in crate::ui) fn read_videos<'a>(_: &'a Detail, _: &'a TranscriptBlock) -> impl Iterator<Item = &'a str> {
    std::iter::empty()
}

pub(in crate::ui) fn forget_cover(_: &mut Detail, _path: &str) {}

pub(in crate::ui) fn sent_video(
    _: &Detail,
    _id: &str,
    _path: &str,
    _height: Option<f32>,
    _scale: f32,
    _named: impl FnOnce() -> AnyElement,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn hold_under_videos(_: &Detail, _: Option<String>, _: &ScrollHandle) -> Option<Canvas<()>> {
    None
}

pub(in crate::ui) fn close_inner_file(_: &mut Detail) -> bool {
    false
}

pub(in crate::ui) fn file_viewer_focus(_: &mut Detail) -> Option<SharedString> {
    None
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

pub(in crate::ui) fn panel_file_read_again(_: &mut Root, _: &App) {}

pub(in crate::ui) fn panel_file_read(_: &mut Root, _path: &str, _shown: bool, _: &mut Context<Root>) {}

pub(in crate::ui) fn panel_file_button(_: &Detail, _path: &str, _: &Stop, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// A block of code is its text, whatever it says.
pub(in crate::ui) fn diagram(_: Session, _: &Fence, _writing: bool, _: &Md) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn diagram_saved(_: &Detail) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn panel_drawn(_: &Detail, _path: &str, _text: &str, _blocks: &[Block]) {}

pub(in crate::ui) fn hold_text(
    _: &Detail,
    _name: &'static str,
    _within: Option<&ScrollHandle>,
    _under: Pixels,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn hold_box(_: &Detail, _key: &str, _within: &ScrollHandle) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn diagram_had_keys(_: &Detail, _: &Window) -> bool {
    false
}

/// The panel shows a text as its lines, as Markdown or as a picture, and as nothing else.
#[derive(Default)]
pub(in crate::ui) struct PanelView;

impl PanelView {
    pub(in crate::ui) fn read(
        &mut self,
        _path: &str,
        _text: Option<&SharedString>,
        _: &Stops,
        _: &ScrollHandle,
        _: &WeakEntity<Root>,
        _: &mut Context<DockView>,
    ) {
    }

    pub(in crate::ui) fn is_drawn(&self) -> bool {
        false
    }

    pub(in crate::ui) fn render(&self, _height: f32) -> Option<AnyElement> {
        None
    }

    pub(in crate::ui) fn only_text(&self) -> Option<AnyElement> {
        None
    }

    pub(in crate::ui) fn said(&self, _path: &str) -> Option<AnyElement> {
        None
    }

    pub(in crate::ui) fn picked_text(&self, _: &App) -> Option<String> {
        None
    }

    pub(in crate::ui) fn let_go(&self, _: &mut App) {}
}
