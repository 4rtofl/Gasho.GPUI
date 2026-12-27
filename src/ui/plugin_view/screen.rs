// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view's handler asks of the screen ([`ScreenAction`]), and the notices it has it show.

use std::time::Duration;

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::SessionRef;
use gasho_gpui::plugin_views::{ScreenAction, ViewKey};
use gpui::{AnyElement, ClipboardItem, Context, Task, deferred, div, prelude::*, px};
use serde_json::Value;

use super::super::Root;
use super::super::dialogs::MODAL_PRIORITY;
use super::super::theme::*;
use super::pages;

/// How long a notice shows.
const SHOWN: Duration = Duration::from_secs(5);
/// The most notices shown at once: the newest.
const MOST: usize = 3;

/// The notices the plugins have the screen show (`toast`), at its bottom, each until its time is up.
#[derive(Default)]
pub(super) struct Toasts {
    said: u64,
    shown: Vec<(u64, String, Task<()>)>,
}

impl Toasts {
    /// How many lines show.
    pub(super) fn count(&self) -> usize {
        self.shown.len()
    }

    pub(super) fn render(&self) -> Option<AnyElement> {
        if self.shown.is_empty() {
            return None;
        }
        let toasts = self.shown.iter().map(|(n, message, _)| {
            div()
                .debug_selector(move || format!("plugin-toast-{n}"))
                .max_w(px(384.))
                .px(px(14.))
                .py(px(10.))
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE_RAISED())
                .text_color(FOREGROUND())
                .tw_text_sm()
                .shadow(TwShadow::Lg.layers())
                .child(message.clone())
        });
        let toasts = div()
            .absolute()
            .bottom(px(16.))
            .left_0()
            .right_0()
            .px(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .children(toasts);
        Some(deferred(toasts).with_priority(MODAL_PRIORITY).into_any_element())
    }
}

impl Root {
    /// Does on the screen what a view, `from`, asks, in order ([`Self::plugin_asks`] says which are to be).
    pub(super) fn do_on_screen(&mut self, from: &ViewKey, actions: &[Value], cx: &mut Context<Self>) {
        for action in actions.iter().filter_map(ScreenAction::from_json) {
            match action {
                ScreenAction::Toast(message) => self.plugin_toast(message, cx),
                ScreenAction::CopyText(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
                ScreenAction::OpenUrl(url) if url.starts_with("https://") => cx.open_url(&url),
                ScreenAction::OpenUrl(_) => {}
                ScreenAction::OpenSession { machine, session_id } => {
                    self.open_asked_session(&SessionRef { machine, session_id }, cx);
                }
                to => self.go_to_plugin_place(from, to, cx),
            }
        }
    }

    /// The session `of`, which a view leads to: from under an image or a file open over it too.
    pub(super) fn open_asked_session(&mut self, of: &SessionRef, cx: &mut Context<Self>) {
        self.close_viewer(cx);
        self.open_session(&of.machine, &of.session_id, cx);
        self.leave_plugin_detail(cx);
    }

    /// Goes where a view of `from`'s plugin asks, among the places of the plugins' views: a page, and, from a page, the
    /// panel beside it ([`pages`]); the panels beside a session and the worktree's tabs (`panels.rs`).
    pub(super) fn go_to_plugin_place(&mut self, from: &ViewKey, to: ScreenAction, cx: &mut Context<Self>) {
        match to {
            ScreenAction::OpenPage { page, params } => self.open_plugin_page(&from.plugin, page, params, cx),
            ScreenAction::OpenPanel { panel, params, replace } if pages::on_page(from) => {
                self.open_page_panel(from, panel, params, replace, cx);
            }
            ScreenAction::ClosePanel if pages::on_page(from) => self.close_page_panel_of(from, cx),
            ScreenAction::OpenPanel { panel, params, replace } => {
                self.open_asked_panel(from, panel, params, replace, cx);
            }
            ScreenAction::ClosePanel => self.close_asked_panel(from, cx),
            ScreenAction::OpenWorktreeView {
                machine,
                path,
                view,
                params,
            } => {
                let at = PluginAt {
                    plugin: from.plugin.clone(),
                    id: view,
                    params,
                };
                self.open_asked_tab(machine, path, at, cx);
            }
            to @ (ScreenAction::OpenSessionPanel { .. }
            | ScreenAction::ReplacePage { .. }
            | ScreenAction::ReplaceWorktreeView { .. }
            | ScreenAction::OpenGasho(_)) => self.go_where_asked(from, to, cx),
            // Done by [`Self::plugin_asks`].
            ScreenAction::Keep { .. } | ScreenAction::Notify(_) => {}
            ScreenAction::EndTerminal { machine, session_id } => {
                self.end_plugin_terminal(&from.plugin, &SessionRef { machine, session_id }, cx);
            }
            ScreenAction::SendInput {
                machine,
                session_id,
                text,
            } => self.send_plugin_input(&from.plugin, SessionRef { machine, session_id }, text, cx),
            // Done by [`Self::do_on_screen`].
            ScreenAction::OpenSession { .. }
            | ScreenAction::OpenUrl(_)
            | ScreenAction::Toast(_)
            | ScreenAction::CopyText(_) => {}
        }
    }

    pub(super) fn plugin_toast(&mut self, message: String, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let toasts = &mut live.plugin_views.toasts;
        toasts.said += 1;
        let n = toasts.said;
        let gone = cx.spawn(async move |root, cx| {
            cx.background_executor().timer(SHOWN).await;
            root.update(cx, |root, cx| {
                if let Some(live) = root.live_mut() {
                    live.plugin_views.toasts.shown.retain(|(of, ..)| *of != n);
                }
                root.redraw_plugin_layer(cx);
            })
            .ok();
        });
        toasts.shown.push((n, message, gone));
        let past = toasts.shown.len().saturating_sub(MOST);
        toasts.shown.drain(..past);
        self.redraw_plugin_layer(cx);
    }
}
