// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A mail in the Viewer: its subject, who wrote it to whom and when, the files attached to it, and its text, which all
//! scroll together. A file pressed opens over the mail (`inner.rs`), or is saved by its button.

use std::ops::Range;
use std::sync::Arc;

use gasho_gpui::file_text::format_bytes;
use gasho_gpui::image_view::is_attached_image;
use gpui::{AnyElement, App, Context, FontWeight, ScrollHandle, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{FOREGROUND, MUTED_FG, SURFACE_RAISED, TwText, border};
use super::super::touch::ScrollsDown as _;
use super::super::{Root, tooltip};
use super::formats::Format;
use super::inner::InnerFile;
use super::mail::Mail;
use super::text::TextPane;

/// How high the row of an attachment is, as that of a file in an archive.
const ROW_HEIGHT: f32 = 37.;

pub(super) struct MailPane {
    /// The mail the files are taken out of, and its format.
    format: &'static Format,
    bytes: Arc<Vec<u8>>,
    /// Without its text, which is in `text`.
    mail: Mail,
    /// None when it has none to show, which its note says.
    text: Option<TextPane>,
    pub(super) scroll: ScrollHandle,
}

impl MailPane {
    pub(super) fn new(format: &'static Format, bytes: Arc<Vec<u8>>, mut mail: Mail, cx: &App) -> Self {
        let body = std::mem::take(&mut mail.body);
        Self {
            format,
            bytes,
            mail,
            text: (!body.is_empty()).then(|| TextPane::new(&body, cx)),
            scroll: ScrollHandle::new(),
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
        (attachments > 0).then(|| format!("添付 {attachments} 件"))
    }

    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let attachments = self.mail.attachments.len();
        let attachments = (attachments > 0).then(|| {
            lazy_rows(
                attachments,
                cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                    let can_save = root.detail_ref().is_some_and(|detail| detail.saving_file.is_none());
                    root.viewed_mail()
                        .map(|pane| pane.rows(rows, can_save, cx))
                        .unwrap_or_default()
                }),
            )
        });
        let note = self.mail.note.clone().map(|note| {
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
            "" => "（件名なし）".to_owned(),
            subject => subject.to_owned(),
        };
        let selector = format!("file-viewer-mail-subject {subject}");
        let lines = [
            ("差出人", &mail.from),
            ("宛先", &mail.to),
            ("Cc", &mail.cc),
            ("日時", &mail.date),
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
                            .child(div().flex_none().w(px(48.)).text_color(MUTED_FG()).child(label))
                            .child(div().flex_1().min_w_0().child(said.clone()))
                    }),
            )
    }

    fn rows(&self, rows: Range<usize>, can_save: bool, cx: &Context<Root>) -> Vec<AnyElement> {
        rows.filter(|at| *at < self.mail.attachments.len())
            .map(|at| self.row(at, can_save, cx))
            .collect()
    }

    fn row(&self, at: usize, can_save: bool, cx: &Context<Root>) -> AnyElement {
        let file = &self.mail.attachments[at];
        let mark = if is_attached_image(&file.name) {
            "file-image"
        } else {
            "file-text"
        };
        let (name, saved) = (file.name.clone(), file.name.clone());
        let save = panel_button(("file-viewer-attachment-save", at), can_save)
            .debug_selector(move || format!("file-viewer-attachment-save {saved}"))
            .tooltip(tooltip::text_on_viewer("この端末に保存する"))
            .child("保存")
            .on_click(cx.listener(move |this, _, _, cx| {
                // Its row would open it, also while another file is saved.
                cx.stop_propagation();
                if can_save {
                    this.save_mail_attachment(at, cx);
                }
            }));
        div()
            .id(("file-viewer-attachment", at))
            .debug_selector(move || format!("file-viewer-attachment {name}"))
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
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            .child(icon(mark, 16., MUTED_FG()))
            .child(
                div()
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
                    .text_color(MUTED_FG())
                    .child(format_bytes(file.size)),
            )
            .child(div().flex_none().w(px(52.)).flex().justify_end().child(save))
            .on_click(cx.listener(move |this, _, _, cx| this.open_mail_attachment(at, cx)))
            .into_any_element()
    }
}

impl Root {
    /// The file `at` of those attached to the mail in the Viewer: what takes it out, where it is, its name and its size.
    fn attachment_of_mail(&mut self, at: usize) -> Option<(InnerFile, String, String, u64)> {
        let mail = self.detail_ref()?.file_viewing.open.as_ref()?.path.clone();
        let pane = self.viewed_mail()?;
        let file = pane.mail.attachments.get(at)?;
        let inner = InnerFile {
            format: pane.format,
            bytes: pane.bytes.clone(),
            part: at,
        };
        Some((inner, format!("{mail}/{}", file.name), file.name.clone(), file.size))
    }

    fn open_mail_attachment(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some((file, path, name, size)) = self.attachment_of_mail(at) {
            self.open_inner_file(file, path, name, size, cx);
        }
    }

    fn save_mail_attachment(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some((file, path, name, _)) = self.attachment_of_mail(at) else {
            return;
        };
        self.viewed_file_pressed();
        self.save_inner_file(&file, path, &name, cx);
    }
}
