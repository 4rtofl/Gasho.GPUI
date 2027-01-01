// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! file-viewer in Gasho Canary on a computer: the Viewer of the files of any format (`ui/file_viewer.rs`).

use gasho_gpui::markdown::Block;
use gasho_gpui::state::TranscriptBlock;
use gpui::{
    AnyElement, App, Canvas, Context, Entity, FocusHandle, InteractiveElement, Keystroke, Pixels, ScrollHandle,
    SharedString, Size, Window,
};

use super::super::input::TextInput;
use super::super::markdown_view::{Fence, Md, Session};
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

/// Whether a mail is what is seen in the Viewer, which Space goes on in.
pub(in crate::ui) fn viewing_mail(detail: &Detail) -> bool {
    viewer::is_mail(detail)
}

/// The field of what the file open is drawn as, as the search of a JSON's tree and the text of a font are, which the
/// window leaves the keys to.
pub(in crate::ui) fn file_field<'a>(root: &'a Root, cx: &'a App) -> Option<&'a Entity<TextInput>> {
    viewer::field(root, cx)
}

/// What the file panel draws the text of a CSV, a JSON or a Mermaid as, in place of its lines (file-viewer,
/// 4rtofl/Gasho.Epic#1265 and 4rtofl/Gasho.Epic#1278).
pub(in crate::ui) use super::super::file_viewer::PanelView;

/// Whether the text or the pages of the file open in the Viewer have the keys, or the table of one in the file panel:
/// the window then leaves them to it.
pub(in crate::ui) fn file_text_focused(root: &Root, window: &Window, cx: &App) -> bool {
    viewer::text_focused(root, window, cx)
}

/// The keys that scroll the text, the book, the list, the pages or the mail open in the Viewer, and pick all of a text or
/// of a book's chapter, those that go through its slides, scroll what it is drawn as, go from cell to cell of its table,
/// and those that play its sound or its video and take it elsewhere: whether `keystroke` was one.
pub(in crate::ui) fn viewed_file_key(
    root: &mut Root,
    keystroke: &Keystroke,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> bool {
    root.viewed_table_key(keystroke, window, cx)
        || root.viewed_text_key(keystroke, window, cx)
        || root.viewed_book_key(keystroke, window, cx)
        || root.viewed_view_key(keystroke, window, cx)
        || root.viewed_archive_key(keystroke, cx)
        || root.viewed_mail_key(keystroke, window, cx)
        || root.viewed_pages_key(keystroke, window, cx)
        || root.viewed_sound_key(keystroke, cx)
        || root.viewed_video_key(keystroke, window, cx)
}

/// What is picked of the text of the file open in the Viewer, which Ctrl+C (⌘C) copies.
pub(in crate::ui) fn picked_of_viewed_file(root: &Root, cx: &App) -> Option<String> {
    viewer::picked_text(root, cx)
}

/// The conversation was just told what came of saving the file at `path`.
pub(in crate::ui) fn told_of_file(detail: &mut Detail, path: &str) {
    viewer::told_of(detail, path);
}

pub(in crate::ui) fn close_file(detail: &mut Detail) {
    viewer::close(detail);
}

/// What the Viewer has is shown as its text (`source`), or as what it says.
pub(in crate::ui) fn show_viewed_source(root: &mut Root, source: bool, cx: &mut Context<Root>) {
    root.set_viewed_source(source, cx);
}

/// What the keys go back to, once, in a file shown again as a diagram of its text closed.
pub(in crate::ui) fn back_in_file(detail: &mut Detail) -> Option<FocusHandle> {
    viewer::back_to(detail)
}

/// A video of the Viewer goes back in it from the whole screen: whether it was over it.
pub(in crate::ui) fn leave_full_screen(root: &mut Root, cx: &mut Context<Root>) -> bool {
    root.leave_viewed_full_screen(cx)
}

/// Whether a video of the Viewer takes the whole screen, over the window's own buttons too.
pub(in crate::ui) fn takes_full_screen(root: &Root, cx: &App) -> bool {
    root.viewer_shown(cx) && root.detail_ref().is_some_and(viewer::takes_full_screen)
}

/// Whether one has the window be the whole screen, or it is on its way there or back.
pub(in crate::ui) fn video_has_window() -> bool {
    viewer::has_window()
}

/// The first pictures of the videos Claude sent (4rtofl/Gasho.Epic#1268) are read with the images it sent…
pub(in crate::ui) fn read_covers(root: &mut Root, cx: &mut Context<Root>) {
    root.read_covers(cx);
}

/// …those that could not be, once more after this…
pub(in crate::ui) fn forget_failed_covers(detail: &mut Detail) {
    viewer::forget_failed_covers(detail);
}

/// …those read already of what `block` sends, again as Claude sends them again…
pub(in crate::ui) fn read_videos<'a>(detail: &'a Detail, block: &'a TranscriptBlock) -> impl Iterator<Item = &'a str> {
    viewer::read_videos(detail, block)
}

pub(in crate::ui) fn forget_cover(detail: &mut Detail, path: &str) {
    viewer::forget_cover(detail, path);
}

/// …and open them in the Viewer from the conversation, `height` high in it. One that is not played, or with no `height` as
/// the working server is away, is `named` in its place. None of a file the Viewer plays no video of, which is listed with
/// the other files.
pub(in crate::ui) fn sent_video(
    detail: &Detail,
    id: &str,
    path: &str,
    height: Option<f32>,
    scale: f32,
    named: impl FnOnce() -> AnyElement,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::sent_video(detail, id, path, height, scale, named, cx)
}

/// What is read under one stays where it is as it takes more room or less: this goes before the box `scroll` scrolls.
pub(in crate::ui) fn hold_under_videos(
    detail: &Detail,
    page: Option<String>,
    scroll: &ScrollHandle,
) -> Option<Canvas<()>> {
    Some(viewer::hold_under_videos(detail, page, scroll))
}

/// Closes a file or an image opened from an archive or a mail in the Viewer, or a diagram opened from the text of a file,
/// which is then shown again: false when none is open.
pub(in crate::ui) fn close_inner_file(detail: &mut Detail) -> bool {
    viewer::close_inner(detail)
}

/// The control of the Viewer to give the keys to, once: the one such a file was opened by, as it closes, or the first
/// of such an image, as it comes.
pub(in crate::ui) fn file_viewer_focus(detail: &mut Detail) -> Option<SharedString> {
    viewer::take_focus(detail)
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
pub(in crate::ui) fn panel_file_read_again(root: &mut Root, cx: &App) {
    root.panel_file_read_again(cx);
}

/// …and has read it: the Viewer opens one the panel has nothing of to show (`shown`)…
pub(in crate::ui) fn panel_file_read(root: &mut Root, path: &str, shown: bool, cx: &mut Context<Root>) {
    root.panel_file_read(path, shown, cx);
}

/// …and opens it again, once closed, from beside what the panel says or shows of it.
pub(in crate::ui) fn panel_file_button(
    detail: &Detail,
    path: &str,
    stop: &Stop,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::panel_file_button(detail, path, stop, cx)
}

/// The block of code `block` of a Markdown as the diagram it says, once the agent `writing` it has written all of it
/// (file-viewer, 4rtofl/Gasho.Epic#1278).
pub(in crate::ui) fn diagram(session: Session, block: &Fence, writing: bool, md: &Md) -> Option<AnyElement> {
    viewer::render_fence(session, block, writing, md)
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
