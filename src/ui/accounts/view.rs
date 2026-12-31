// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The accounts' screen as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps
//! what the screen shows, and is drawn from gpui's cache where [`Root`] lays it out. The list beside the アカウント button
//! shows the same, and is drawn with what lies over the window ([`super::render`]): [`Root::accounts_changed`] draws
//! again the one that shows.

use gpui::{Context, Empty, Render, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, dialogs::account_add::AddFields, parts::Parts, window_controls};
use super::Accounts;

pub(in crate::ui) struct AccountsView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: Accounts,
    /// What is typed in the dialog that adds an account.
    pub(in crate::ui) add: AddFields,
}

impl AccountsView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page: Accounts::default(),
            add: AddFields::new(cx),
        }
    }

    /// Forgets all the accounts show, and what they wait for: another registration signs in, or none.
    pub(in crate::ui) fn reset(&mut self, cx: &mut Context<Self>) {
        self.page = Accounts::default();
        cx.notify();
    }
}

impl Render for AccountsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        let page = &self.page;
        self.root
            .update(cx, |root, cx| {
                let over = &root.parts.screen_motion;
                root.parts.screen_drawn();
                let Screen::Connected(live) = &root.screen else {
                    return Empty.into_any_element();
                };
                let screen = super::render_page(live, page, root.sidebar.narrow, over, cx);
                Parts::dragged_by_its_top(screen)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}
