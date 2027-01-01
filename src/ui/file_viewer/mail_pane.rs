// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A mail in the Viewer: its subject, who wrote it to whom and when, the files attached to it, and its text, which all
//! scroll together. A file pressed opens over the mail (`inner.rs`), or is saved by its button.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use gasho_gpui::file_text::format_bytes;
use gasho_gpui::i18n;
use gasho_gpui::image_view::is_attached_image;
use gpui::{AnyElement, App, Context, FontWeight, Keystroke, ScrollHandle, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::dock_panel::panel_button;
use super::super::focus_ring::{FocusRingExt as _, key_pressed_last};
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, Stops, act};
use super::super::theme::{FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, TwText, border};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, tooltip};
use super::formats::Format;
use super::inner::InnerFile;
use super::mail::{Attachment, Mail};
use super::text::{TextPane, scroll_by};
use super::{FileViewer, Stage};

/// How high the row of an attachment is, as that of a file in an archive.
const ROW_HEIGHT: f32 = 37.;

/// What the ids of the row of an attachment and of its button begin with among the controls of the Viewer, before its
/// number.
const ROW: &str = "mail-row-";
const SAVE: &str = "mail-save-";

pub(super) struct MailPane {
    /// The mail the files are taken out of, and its format.
    format: &'static Format,
    bytes: Arc<Vec<u8>>,
    /// Without its text, which is in `text`.
    mail: Mail,
    /// Where each of its attachments is ([`paths`]).
    paths: Vec<String>,
    /// None when it has none to show, which its note says.
    text: Option<TextPane>,
    /// The attachment opened last.
    opened: Option<usize>,
    /// Scrolls the text too.
    pub(super) scroll: ScrollHandle,
}

impl MailPane {
    pub(super) fn new(format: &'static Format, bytes: Arc<Vec<u8>>, mut mail: Mail, cx: &App) -> Self {
        let body = std::mem::take(&mut mail.body);
        for (at, file) in mail.attachments.iter_mut().enumerate() {
            if file.unnamed {
                let extension = std::mem::take(&mut file.name);
                file.name = i18n::text_with(
                    "viewer-mail-unnamed",
                    [("number", i18n::plain(at + 1)), ("extension", extension.into())],
                );
            }
        }
        let scroll = ScrollHandle::new();
        Self {
            format,
            bytes,
            paths: paths(&mail.attachments),
            mail,
            text: (!body.is_empty()).then(|| TextPane::of_mail(&body, scroll.clone(), cx)),
            opened: None,
            scroll,
        }
    }

    pub(super) fn text(&self) -> Option<&TextPane> {
        self.text.as_ref()
    }

    pub(super) fn text_mut(&mut self) -> Option<&mut TextPane> {
        self.text.as_mut()
    }

    /// How many files are attached to it, if any is.
    pub(super) fn facts(&self) -> Option<String> {
        let attachments = self.mail.attachments.len();
        (attachments > 0).then(|| i18n::text_with("viewer-mail-facts", [("count", i18n::plain(attachments))]))
    }

    /// The control the attachment opened last was opened by, which has the keys again as it closes.
    pub(super) fn opener(&self) -> Option<SharedString> {
        self.opened.map(|at| format!("{ROW}{at}").into())
    }

    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let attachments = self.mail.attachments.len();
        let attachments = (attachments > 0).then(|| {
            let view = cx.entity();
            lazy_rows(
                attachments,
                cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                    let Some(detail) = root.detail_ref() else {
                        return Vec::new();
                    };
                    mail_of(detail)
                        .map(|pane| pane.rows(rows, detail, cx))
                        .unwrap_or_default()
                }),
            )
            .focused_from(move |window, cx| row_of(&view.read(cx).detail_ref()?.viewer_stops.focused_id(window)?))
        });
        let note = self.mail.note.as_ref().map(|note| {
            let note = SharedString::from(i18n::text(note));
            let selector = format!("file-viewer-mail-note {note}");
            div()
                .debug_selector(move || selector)
                .px_4()
                .py_3()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(note)
        });
        div()
            .id("file-viewer-mail")
            .debug_selector(|| "file-viewer-mail".into())
            .flex_1()
            .min_h_0()
            .scroll_down()
            .restrict_scroll_to_axis()
            .track_scroll(&self.scroll)
            .child(self.heading())
            .children(attachments)
            .children(self.text.as_ref().map(|text| text.body(cx)))
            .children(note)
            .scrollbars()
            .handle(&self.scroll)
    }

    /// The subject, and under it who wrote the mail to whom and when.
    fn heading(&self) -> impl IntoElement + use<> {
        let mail = &self.mail;
        let subject = match mail.subject.as_str() {
            "" => i18n::text("viewer-mail-no-subject").into_owned(),
            subject => subject.to_owned(),
        };
        let selector = format!("file-viewer-mail-subject {subject}");
        let lines = [
            (i18n::text("viewer-mail-from"), &mail.from),
            (i18n::text("viewer-mail-to"), &mail.to),
            (i18n::text("viewer-mail-cc"), &mail.cc),
            (i18n::text("viewer-mail-date"), &mail.date),
        ];
        div()
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap_1()
            .border_b_1()
            .border_color(border())
            .text_color(FOREGROUND())
            .child(
                div()
                    .debug_selector(move || selector)
                    .pb_1()
                    .tw_text_base()
                    .font_weight(FontWeight::MEDIUM)
                    .child(subject),
            )
            .children(
                lines
                    .into_iter()
                    .filter(|(_, said)| !said.is_empty())
                    .map(|(label, said)| {
                        let selector = format!("file-viewer-mail-line {label} {said}");
                        div()
                            .debug_selector(move || selector)
                            .flex()
                            .gap_3()
                            .tw_text_sm()
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(48.))
                                    .text_color(MUTED_FG())
                                    .child(SharedString::from(label)),
                            )
                            .child(div().flex_1().min_w_0().child(said.clone()))
                    }),
            )
    }

    fn rows(&self, rows: Range<usize>, detail: &Detail, cx: &Context<Root>) -> Vec<AnyElement> {
        let mail = detail
            .file_viewing
            .open
            .as_ref()
            .and_then(|viewer| viewer.path.as_deref())
            .unwrap_or_default();
        // One file is saved at a time.
        let saving = (detail.saving_file.as_ref())
            .map(|(_, path)| path.strip_prefix(mail).and_then(|path| path.strip_prefix('/')));
        rows.filter(|at| *at < self.mail.attachments.len())
            .map(|at| self.row(at, saving, &detail.viewer_stops, cx))
            .collect()
    }

    /// `saving`: where in the mail the file being saved is, or none when it is another's.
    fn row(&self, at: usize, saving: Option<Option<&str>>, stops: &Stops, cx: &Context<Root>) -> AnyElement {
        let file = &self.mail.attachments[at];
        let mark = if is_attached_image(&file.name) {
            "file-image"
        } else {
            "file-text"
        };
        let (name, called, saved) = (file.name.clone(), file.name.clone(), file.name.clone());
        let saving_it = (saving.flatten()).is_some_and(|path| path == self.paths[at]);
        let stop = stops.stop_in(format!("{SAVE}{at}"), &self.scroll, cx);
        let save = panel_button(("file-viewer-attachment-save", at), saving.is_none())
            .debug_selector(move || format!("file-viewer-attachment-save {saved}"))
            .tooltip(tooltip::text_on_viewer(if saving.is_some() && !saving_it {
                i18n::text("viewer-save-tip-busy")
            } else {
                i18n::text("viewer-save-tip")
            }))
            .child(if saving_it {
                div()
                    .debug_selector(move || format!("file-viewer-attachment-saving {at}"))
                    .child(SharedString::from(i18n::text("viewer-saving")))
            } else {
                div().child(SharedString::from(i18n::text("viewer-save")))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                // Its row would open it, also while another file is saved.
                cx.stop_propagation();
                if let Some(detail) = this.detail_ref() {
                    window.focus(&detail.viewer_stops.get(format!("{SAVE}{at}"), cx), cx);
                }
                this.save_mail_attachment(at, cx);
            }))
            .focus_ring(Some(&stop.focus))
            .button_outline();
        // As high as the row, which comes into view with the button.
        let save = div()
            .relative()
            .h_full()
            .flex()
            .items_center()
            .child(save)
            .child(stop.holder(
                BUTTON_KEYS,
                act(cx, move |this, _, cx| this.save_mail_attachment(at, cx)),
            ));
        let stop = stops.stop_in(format!("{ROW}{at}"), &self.scroll, cx);
        div()
            .id(("file-viewer-attachment", at))
            .debug_selector(move || format!("file-viewer-attachment {name}"))
            .relative()
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap_2()
            .pl_4()
            .pr_3()
            .border_b_1()
            .border_color(border())
            .cursor_pointer()
            .hover_now(|b| b.bg(HIGHLIGHT()))
            // Before its button, as Tab goes through them.
            .child(stop.holder(
                BUTTON_KEYS,
                act(cx, move |this, window, cx| this.open_mail_attachment(at, window, cx)),
            ))
            .child(icon(mark, 16., MUTED_FG()))
            .child(
                div()
                    .id(("file-viewer-attachment-name", at))
                    .debug_selector(move || format!("file-viewer-attachment-name {called}"))
                    .tooltip(tooltip::text_on_viewer(file.name.clone()))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .child(file.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .tw_text_xs()
                    .tabular_nums()
                    .text_color(MUTED_ON_GRAY())
                    .child(format_bytes(file.size)),
            )
            .child(
                div()
                    .flex_none()
                    // Wider for 「保存中…」 alone.
                    .min_w(px(52.))
                    .h_full()
                    .flex()
                    .justify_end()
                    .child(save),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.open_mail_attachment(at, window, cx)))
            .focus_ring(Some(&stop.focus))
            // The rows are as wide as the box that cuts them.
            .inset()
            .into_any_element()
    }
}

/// Where each of `attachments` is in the mail: its name, and a number when another before it is there already.
fn paths(attachments: &[Attachment]) -> Vec<String> {
    let mut taken = HashSet::new();
    let mut tried: HashMap<&str, usize> = HashMap::new();
    let mut paths = Vec::with_capacity(attachments.len());
    for Attachment { name, .. } in attachments {
        let tried = tried.entry(name).or_default();
        let path = loop {
            *tried += 1;
            let path = match *tried {
                1 => name.clone(),
                number => format!("{name} ({number})"),
            };
            if taken.insert(path.clone()) {
                break path;
            }
        };
        paths.push(path);
    }
    paths
}

/// The mail open in the Viewer.
fn mail_of(detail: &Detail) -> Option<&MailPane> {
    match &detail.file_viewing.open {
        Some(FileViewer {
            stage: Stage::Mail(pane),
            ..
        }) => Some(pane),
        _ => None,
    }
}

/// The attachment whose row the control `id` of the Viewer is, or whose button it is.
fn row_of(id: &str) -> Option<usize> {
    let at = id.strip_prefix(ROW).or_else(|| id.strip_prefix(SAVE))?;
    at.parse().ok()
}

impl Root {
    /// The keys that scroll a page in a browser scroll the mail, one with no text too, but not under an image of it:
    /// whether `keystroke` was one of them. Space presses the button it is on.
    pub(in crate::ui) fn viewed_mail_key(
        &mut self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let modifiers = keystroke.modifiers;
        let commands = modifiers.control || modifiers.alt || modifiers.platform;
        let on_button = self.presses_in_viewer("space", window);
        let taken = self.detail_ref().is_some_and(|detail| {
            let Some(pane) = mail_of(detail).filter(|_| detail.file_viewing.image.is_none()) else {
                return false;
            };
            match keystroke.key.as_str() {
                "space" if commands || on_button => false,
                "space" => scroll_by(&pane.scroll, if modifiers.shift { "pageup" } else { "pagedown" }),
                key => !modifiers.modified() && scroll_by(&pane.scroll, key),
            }
        });
        if taken {
            cx.notify();
        }
        taken
    }

    /// The file `at` of those attached to the mail in the Viewer: what takes it out, where it is, its name and its size.
    fn attachment_of_mail(&self, at: usize) -> Option<(InnerFile, String, String, u64)> {
        let detail = self.detail_ref()?;
        let mail = detail.file_viewing.open.as_ref()?.path.as_deref()?;
        let pane = mail_of(detail)?;
        let file = pane.mail.attachments.get(at)?;
        let inner = InnerFile {
            format: pane.format,
            bytes: pane.bytes.clone(),
            part: at,
        };
        let path = format!("{mail}/{}", pane.paths[at]);
        Some((inner, path, file.name.clone(), file.size))
    }

    fn open_mail_attachment(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some((file, path, name, size)) = self.attachment_of_mail(at) else {
            return;
        };
        if let Some(pane) = self.viewed_mail() {
            pane.opened = Some(at);
        }
        self.open_inner_file(file, path, name, size, cx);
        // The row goes with the mail: the keys come to the first button, or to the window when the mouse pressed it, as
        // when the Viewer opens.
        let close =
            (self.detail_ref().filter(|_| key_pressed_last(cx))).map(|detail| detail.viewer_stops.get("close", cx));
        window.focus(&close.unwrap_or_else(|| self.focus.clone()), cx);
    }

    fn save_mail_attachment(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.detail_ref().is_none_or(|detail| detail.saving_file.is_some()) {
            return;
        }
        let Some((file, path, name, _)) = self.attachment_of_mail(at) else {
            return;
        };
        self.save_inner_file(&file, path, &name, cx);
    }
}
