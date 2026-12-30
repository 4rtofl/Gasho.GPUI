// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The panel of the session as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it
//! keeps the files, the Git graph, the terminal and the browser, of which it shows one at a time, and is drawn from gpui's cache where
//! [`Root`] lays it out, beside the conversation or in its place. Which one is open, and how wide, is [`Root`]'s: the
//! place it is at is one of the window's, as the route, and the rest of the window is laid out by its width.

use gpui::{App, Context, Empty, Entity, FocusHandle, Render, WeakEntity, Window, prelude::*};

use gasho_gpui::config::PanelFlags;

#[cfg(feature = "canary")]
use super::super::browser_panel::Browser;
use super::super::files_panel::Files;
use super::super::graph_panel::GraphPanel;
use super::super::{Root, SidePanel, terminal};

pub(in crate::ui) struct DockView {
    pub(in crate::ui) root: WeakEntity<Root>,
    pub(in crate::ui) files: Files,
    pub(in crate::ui) graph: GraphPanel,
    pub(in crate::ui) terminal: Option<Entity<terminal::Panel>>,
    pub(in crate::ui) terminal_focus: FocusHandle,
    /// The IntegratedBrowser of the session.
    #[cfg(feature = "canary")]
    pub(in crate::ui) browser: Entity<Browser>,
    /// What the panel beside the conversation holds, which takes the keys as it is clicked, as a page's element does:
    /// Esc pressed in it closes it ([`Root::in_docked_panel`]).
    pub(in crate::ui) focus: FocusHandle,
}

impl DockView {
    /// Nothing read yet, shown as it was left (`flags`).
    pub(in crate::ui) fn new(root: WeakEntity<Root>, flags: &PanelFlags, cx: &mut Context<Self>) -> Self {
        #[cfg(feature = "canary")]
        let browser = {
            let root = root.clone();
            cx.new(|cx| Browser::new(root, cx))
        };
        Self {
            root,
            files: Files::new(flags),
            graph: GraphPanel::new(!flags.branches_folded),
            terminal: None,
            terminal_focus: cx.focus_handle(),
            #[cfg(feature = "canary")]
            browser,
            focus: cx.focus_handle(),
        }
    }

    /// Whether what `panel` shows is being read, and why it could not be.
    pub(super) fn reading(&mut self, panel: &SidePanel) -> (&mut bool, &mut Option<String>) {
        if matches!(panel, SidePanel::Graph { .. }) {
            (&mut self.graph.loading, &mut self.graph.error)
        } else {
            (&mut self.files.loading, &mut self.files.error)
        }
    }

    /// The registration ended: what is written in the files stays, until [`Files::forget_drafts`], and so does how the
    /// panel shows them and the graph, which is this machine's (gasho-web's localStorage). What was read is the account's.
    pub(in crate::ui) fn reset(&mut self, cx: &mut Context<Self>) {
        self.files.release_image(cx);
        self.graph = GraphPanel::new(self.graph.branches_open());
        self.files = std::mem::take(&mut self.files).signed_out();
        #[cfg(feature = "canary")]
        self.browser.update(cx, Browser::reset);
        cx.notify();
    }
}

impl Render for DockView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let view = &*self;
        self.root
            .update(cx, |root, cx| {
                root.parts.dock_motion.clear();
                let room = root.parts.dock_room();
                root.alone_panel(view, room, cx)
                    .or_else(|| root.docked_panel(view, room, window, cx))
                    .unwrap_or_else(|| Empty.into_any_element())
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

impl Root {
    /// What the panel shows changed: it is drawn again, and [`Root`] only while the panel's heading is in its top bar.
    pub(in crate::ui) fn panel_shows(&self, cx: &mut Context<Self>) {
        if self.panel_alone() {
            cx.notify();
        } else {
            App::notify(cx, self.dock.entity_id());
        }
    }
}
