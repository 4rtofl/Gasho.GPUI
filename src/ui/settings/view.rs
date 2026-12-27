// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The settings as a view of their own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps what
//! they show and their fields, and is drawn from gpui's cache. Gasho's are a screen, drawn where [`Root`] lays it out;
//! Gasho Canary's a dialog, drawn over the window, whose being open is [`Root`]'s as that of the other dialogs. Their
//! categories in the sidebar are drawn from the same with the rest of [`Root`].

use std::ops::Index;

use gasho_gpui::state::ClientToHub;
use gpui::{AnyElement, Context, Empty, Entity, Render, Task, WeakEntity, Window, div, prelude::*};

use super::super::input::{Placeholder, TextInput};
use super::super::{Live, Root, Screen, parts::Parts, trial, window_controls};
use super::{Change, PendingChange, SETTINGS_TIMEOUT, Settings, heading_field};

/// A field of the settings' own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum SettingsField {
    /// 「設定を探す」.
    Query,
    /// The heading to add.
    HeadingNew,
    /// The name of the heading being renamed ([`Settings::renaming`]).
    HeadingTitle,
}

impl SettingsField {
    pub(in crate::ui) const ALL: [Self; 3] = [Self::Query, Self::HeadingNew, Self::HeadingTitle];
}

pub(in crate::ui) struct SettingsFields {
    query: Entity<TextInput>,
    heading_new: Entity<TextInput>,
    heading_title: Entity<TextInput>,
}

impl Index<SettingsField> for SettingsFields {
    type Output = Entity<TextInput>;

    fn index(&self, field: SettingsField) -> &Entity<TextInput> {
        match field {
            SettingsField::Query => &self.query,
            SettingsField::HeadingNew => &self.heading_new,
            SettingsField::HeadingTitle => &self.heading_title,
        }
    }
}

pub(in crate::ui) struct SettingsView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: Settings,
    pub(in crate::ui) fields: SettingsFields,
}

impl SettingsView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, page: Settings, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page,
            fields: SettingsFields {
                query: cx.new(|cx| {
                    TextInput::new(false, "", Placeholder::Text("app-search-settings"), cx)
                        .search()
                        .tab_stop()
                }),
                heading_new: cx.new(|cx| heading_field(Placeholder::Text("app-new-heading-name"), cx)),
                heading_title: cx.new(|cx| heading_field(Placeholder::Text("app-heading-name"), cx)),
            },
        }
    }

    /// Waits for the answer to the request `id`, and says so where none comes.
    pub(super) fn wait(id: String, cx: &mut Context<Self>) -> Task<()> {
        let timer = cx.background_executor().timer(SETTINGS_TIMEOUT);
        cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                if this.page.timeout(&id) {
                    cx.notify();
                }
            })
            .ok();
        })
    }

    /// Sends `message` as the request `request_id`, unless the last `change` is not answered yet.
    pub(super) fn send_change(
        &mut self,
        live: &Live,
        change: fn(&mut Settings) -> &mut Change,
        request_id: String,
        message: &ClientToHub,
        reset_codex_effort: bool,
        cx: &mut Context<Self>,
    ) {
        let change = change(&mut self.page);
        if change.pending.is_some() {
            return;
        }
        change.error = None;
        match live.send(message) {
            Ok(()) => {
                change.pending = Some(PendingChange {
                    _timeout: Self::wait(request_id.clone(), cx),
                    request_id,
                    reset_codex_effort,
                });
            }
            Err(e) => change.error = Some(e.to_string().into()),
        }
        cx.notify();
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        self.page.sorting_frame(window, cx);
        let view = &*self;
        self.root
            .update(cx, |root, cx| draw(root, view, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

fn draw(root: &Root, view: &SettingsView, cx: &Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let page = root.settings_drawn(live, view, cx);
    if let Some(modal) = trial::settings_modal(root, &page, cx) {
        return div().relative().size_full().child(modal).into_any_element();
    }
    // Nothing of the settings is laid out over the screen, and what was of the one before is gone.
    root.parts.screen_motion.clear();
    Parts::dragged_by_its_top(super::render(&page, cx))
}
