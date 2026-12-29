// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! file-viewer in Gasho Canary on a computer: the Viewer of the files of any format (`ui/file_viewer.rs`).

use gasho_gpui::markdown::Block;
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, InteractiveElement, Keystroke, Pixels, ScrollHandle, Size, Window,
};

use super::super::conversation_pick::Path;
use super::super::input::TextInput;
use super::super::markdown_view::{Md, Session};
use super::super::tab_stops::Stop;
use super::super::{Detail, Root, file_viewer as viewer};
use super::OpenFile;

/// The file at `path` on the working server, called `name`, which the person or Claude sent, opens in the Viewer
/// (file-viewer, 4rtofl/Gasho.Epic#1260).
pub(in crate::ui) fn opens_file(path: &str, name: &str) -> Option<OpenFile> {
    let (path, name) = (path.to_owned(), name.to_owned());
    Some(Box::new(move |root, cx| {
        root.open_file_viewer(path.clone(), name.clone(), None, cx);
    }))
}

pub(in crate::ui) fn viewing_file(detail: &Detail) -> bool {
    viewer::is_open(detail)
}

/// Whether the text of the file open in the Viewer has the keys, which the window then leaves to it.
pub(in crate::ui) fn file_text_focused(root: &Root, window: &Window) -> bool {
    viewer::text_focused(root, window)
}

/// The field of what the file open is drawn as, as the search of a JSON's tree is, which the window leaves the keys to.
pub(in crate::ui) fn file_field(root: &Root) -> Option<&Entity<TextInput>> {
    viewer::field(root)
}

/// What the file panel draws the text of a JSON or a Mermaid as, in place of its lines (file-viewer,
/// 4rtofl/Gasho.Epic#1275 and 4rtofl/Gasho.Epic#1278).
pub(in crate::ui) use super::super::file_viewer::PanelView;

/// The keys that scroll the text of the file open in the Viewer, and pick all of it, scroll what it is drawn as, or go
/// from cell to cell of its table:
/// whether `keystroke` was one.
pub(in crate::ui) fn viewed_file_key(
    root: &mut Root,
    keystroke: &Keystroke,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> bool {
    root.viewed_text_key(keystroke, window, cx)
        || root.viewed_view_key(keystroke, window, cx)
        || root.viewed_table_key(keystroke, window, cx)
}

/// What is picked of the text of the file open in the Viewer, which Ctrl+C (⌘C) copies.
pub(in crate::ui) fn picked_of_viewed_file(root: &Root) -> Option<String> {
    viewer::picked_text(root)
}

/// The conversation was just told what came of saving the file at `path`.
pub(in crate::ui) fn told_of_file(detail: &mut Detail, path: &str) {
    viewer::told_of(detail, path);
}

pub(in crate::ui) fn close_file(detail: &mut Detail) {
    viewer::close(detail);
}

/// A diagram opened from the text of a file open in the Viewer closes, and that is shown again: whether it was one.
pub(in crate::ui) fn back_to_file(detail: &mut Detail) -> bool {
    viewer::back(detail)
}

/// What the Viewer has is shown as its text (`source`), or as what it says.
pub(in crate::ui) fn show_viewed_source(root: &mut Root, source: bool, cx: &mut Context<Root>) {
    root.set_viewed_source(source, cx);
}

/// What the keys go back to in that file.
pub(in crate::ui) fn back_in_file(detail: &mut Detail) -> Option<FocusHandle> {
    viewer::back_to(detail)
}

pub(in crate::ui) fn file_viewer(
    root: &Root,
    online: bool,
    window: Size<Pixels>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::render(root, online, window, cx)
}

/// Hears what the pointer does wherever in the window, for the Viewer not to open by itself once the person went on to
/// something else, for the one the mouse opens to have none of its own pressed by the keys, and for a double click that
/// opens or closes it to press nothing more.
pub(in crate::ui) fn watch_buttons(root: &Entity<Root>) -> Option<AnyElement> {
    Some(viewer::watch_buttons(root))
}

/// The key that opened the Viewer or closed it, kept down, does nothing more.
pub(in crate::ui) fn watch_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    shell.capture_key_down(window.listener_for(root, Root::key_around_viewer))
}

/// The file panel opens the file at `path` of the session's folder…
pub(in crate::ui) fn panel_file_asked(root: &mut Root, path: &str, cx: &App) {
    root.panel_file_asked(path, cx);
}

/// …or is about to read it again by itself, as the working server is back…
pub(in crate::ui) fn panel_file_read_again(root: &mut Root) {
    root.panel_file_read_again();
}

/// …and has read it: the Viewer opens one the panel has nothing of to show (`shown`)…
pub(in crate::ui) fn panel_file_read(root: &mut Root, path: &str, shown: bool, cx: &mut Context<Root>) {
    root.panel_file_read(path, shown, cx);
}

/// …and opens it again, once closed, from under what the panel says of it.
pub(in crate::ui) fn panel_file_button(
    detail: &Detail,
    path: &str,
    stop: &Stop,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::panel_file_button(detail, path, stop, cx)
}

/// The block of code `code` of a Markdown, in `lang`, as the diagram it says (file-viewer, 4rtofl/Gasho.Epic#1278).
pub(in crate::ui) fn diagram(
    session: Session,
    key: &str,
    lang: &str,
    code: &str,
    open: Option<bool>,
    md: &Md,
    path: &Path,
) -> Option<AnyElement> {
    viewer::render_fence(session, key, lang, code, open, md, path)
}

/// What came of saving a diagram, for a session that ended to say: the message box, which says it otherwise, is not there.
pub(in crate::ui) fn diagram_saved(detail: &Detail) -> Option<AnyElement> {
    viewer::diagram_saved(detail)
}

/// Before the panel makes `blocks`, which `text` of the file at `path` says: a diagram written again stays as it was until
/// it is read.
pub(in crate::ui) fn panel_drawn(detail: &Detail, path: &str, text: &str, blocks: &[Block]) {
    viewer::panel_drawn(detail, path, text, blocks);
}

/// Before what `within` scrolls, once the texts in it are made, or without that, before the whole conversation: what is
/// read of them, `name` among the texts of `detail`, stays where it is as a diagram takes the place of its text. `under`:
/// how much of the end of what is seen of it something else is over.
pub(in crate::ui) fn hold_text(
    detail: &Detail,
    name: &'static str,
    within: Option<&ScrollHandle>,
    under: Pixels,
) -> Option<AnyElement> {
    Some(viewer::hold_fences(detail, name, within, under))
}

/// The same, before a box in a text or a card, `key`, which `within` scrolls by itself.
pub(in crate::ui) fn hold_box(detail: &Detail, key: &str, within: &ScrollHandle) -> Option<AnyElement> {
    Some(viewer::hold_boxed_fences(detail, key, within))
}

/// Whether the keys are in a code that is drawn no more, its diagram having taken its place.
pub(in crate::ui) fn diagram_had_keys(detail: &Detail, window: &Window) -> bool {
    viewer::fence_had_keys(detail, window)
}
