// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screens ask the page for on the web ([`gasho_gpui::web_host`]), in place of the OS's dialogs, and what the
//! page tells them.

use gasho_gpui::attachment::{self, IncomingFile};
use gasho_gpui::{config, hub, i18n, web_host};
use gpui::Context;

use super::{Root, SentFile, decode_thumbnail};

/// Takes what the page tells for as long as the app runs: the settings it could not keep, and the notifications
/// pressed.
pub(super) fn follow(cx: &mut Context<Root>) {
    let unsaved = config::tell_unsaved();
    cx.spawn(async move |this, cx| {
        while let Ok(why) = unsaved.recv().await {
            let told = this.update(cx, |this, cx| {
                this.notice = Some(i18n::text_with("app-settings-not-kept", [("why", why.into())]).into());
                cx.notify();
            });
            if told.is_err() {
                return;
            }
        }
    })
    .detach();

    let (tell, pressed) = async_channel::unbounded();
    web_host::on_notification_opened(move |id| {
        tell.try_send(id).ok();
    });
    cx.spawn(async move |this, cx| {
        while let Ok(id) = pressed.recv().await {
            let told = this.update(cx, |this, cx| {
                this.pressed_notification = Some(id);
                this.open_pressed_notification(cx);
            });
            if told.is_err() {
                return;
            }
        }
    })
    .detach();
}

impl Root {
    /// Has the page ask which photos or files to attach.
    pub(super) fn pick_files(&mut self, machine: String, session_id: String, cx: &mut Context<Self>) {
        let svg_renderer = cx.svg_renderer();
        cx.spawn(async move |this, cx| {
            let picked = web_host::pick_files().await;
            this.update(cx, |this, cx| {
                let files = match picked {
                    Ok(files) if files.is_empty() => return,
                    Ok(files) => files,
                    Err(e) => {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript.is_for(&machine, &session_id)
                        {
                            detail.error =
                                Some(i18n::text_with("app-attach-pick-failed", [("error", e.into())]).into());
                            cx.notify();
                        }
                        return;
                    }
                };
                let loaded = files
                    .into_iter()
                    .map(|file| {
                        let mime = Some(file.mime)
                            .filter(|mime| !mime.is_empty())
                            .or_else(|| attachment::guess_mime(&file.name).map(str::to_owned));
                        let mut file = IncomingFile {
                            name: file.name,
                            mime,
                            dedup: None,
                            bytes: file.bytes,
                        };
                        // One too large is refused as it is queued: its picture is not read.
                        let thumb = (file.bytes.len() <= attachment::MAX_FILE_BYTES)
                            .then(|| decode_thumbnail(file.mime.as_deref(), &mut file.bytes, &svg_renderer))
                            .flatten();
                        (file, thumb)
                    })
                    .collect();
                this.finish_attach(&machine, &session_id, loaded, Vec::new(), cx);
            })
            .ok();
        })
        .detach();
    }

    /// Has the page download `file` and show the sheet to share it, which also keeps it in the phone's files.
    pub(super) fn keep_sent_file(&mut self, file: SentFile, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let url = hub::download_url(&file.server, &file.machine, &file.session_id, &file.path);
            let cookie = hub::cookie(&file.device);
            let name = attachment::remote_file_name(&file.path);
            let shared = web_host::share_file(&url, &[("cookie", cookie.as_str())], name).await;
            this.update(cx, |this, cx| {
                if let Some(detail) = this.detail_mut()
                    && detail.transcript.is_for(&file.machine, &file.session_id)
                    && detail.saving_file.as_ref().is_some_and(|(id, _)| *id == file.op_id)
                {
                    detail.saving_file = None;
                    if let Err(e) = shared {
                        detail.error = Some(i18n::text_with("app-file-not-saved", [("error", e.into())]).into());
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
