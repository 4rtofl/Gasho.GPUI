// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app on gasho-daemon's direct way (4rtofl/Gasho.Epic#2164), in Gasho Canary: 設定 › 端末 says that it is, and leads
//! to the form to register with, which registers this machine along with the app, or goes back to the way.
//! Finding the way and speaking on it are in crates/core/src/direct.rs.

use gasho_gpui::{config, direct, i18n};
use gpui::{AnyElement, Context, div, prelude::*};

use super::super::connection::Connection;
use super::super::tab_stops::focusable;
use super::super::theme::{MUTED_FG, TwText, quiet_button};
use super::super::{Root, URL, session_tabs};

/// The direct way the form to register with was opened from, to go back to.
#[derive(Default)]
pub(in crate::ui) struct LeftDirect(Option<String>);

impl LeftDirect {
    /// Whose what was written is, kept as the form is opened.
    pub(in crate::ui) fn server(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

/// Under the button of the form to register with, opened from the direct way: that this machine is registered too, and
/// the way back.
pub(in crate::ui) fn under_register(root: &Root, idle: bool, cx: &Context<Root>) -> Option<AnyElement> {
    root.connection.left_direct.server().map(|_| {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .tw_text_xs()
                    .leading_relaxed()
                    .text_color(MUTED_FG())
                    .child(i18n::text("app-direct-registers-both")),
            )
            .child(focusable(
                quiet_button("direct-back", i18n::text("app-direct-back"), idle)
                    .debug_selector(|| "direct-back".into())
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| this.back_to_direct(cx))),
                &root.auth_stops.get("direct-back", cx),
            ))
            .into_any_element()
    })
}

/// gasho-daemon closed the way `server`, as it was registered with a Gasho server meanwhile: the app is to register
/// there too.
pub(in crate::ui) fn signed_out_by_daemon(root: &mut Root, server: &str, cx: &mut Context<Root>) {
    if let Some(hub) = direct::moved_to(server) {
        root.set_value(URL, &hub, cx);
        root.show_server = true;
        root.message = Some(i18n::text("app-direct-moved").into());
    }
}

/// What the app keeps by this machine's id is under its new one in the settings: taken from there, or what is held here
/// would be written over it.
pub(in crate::ui) fn registered_from_direct(root: &mut Root, cx: &mut Context<Root>) {
    let left = std::mem::take(&mut root.connection.left_direct).0.is_some();
    let saved = root
        .path
        .as_ref()
        .ok()
        .and_then(|path| config::load(path).ok().flatten());
    // The way may be open only since the app was started, which then did not leave it.
    let Some(saved) = saved.filter(|saved| left || root.kept_sidebar.as_ref() != Some(&saved.sidebar)) else {
        return;
    };
    root.restore_sidebar(saved.sidebar, cx);
    root.update_tabs(cx, |tabs| *tabs = session_tabs::TabSort::new(saved.tab_order));
}

/// Leaves the direct way for the form to register with.
pub(in crate::ui) fn register_from_direct(root: &mut Root, cx: &mut Context<Root>) {
    let Some(way) = root.connection.connected().filter(|_| root.task.is_none()) else {
        return;
    };
    root.connection.left_direct = LeftDirect(Some(way.server.clone()));
    root.show_server = true;
    // Nothing is asked of gasho-daemon: no registration ends.
    root.logout(false, cx);
}

impl Root {
    /// Back to the direct way, as the app starts.
    pub(in crate::ui) fn back_to_direct(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let (connection, step) = Connection::start();
        self.connection = connection;
        self.message = None;
        self.take_step(step, cx);
    }
}
