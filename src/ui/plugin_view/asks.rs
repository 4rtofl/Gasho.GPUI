// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The places a plugin has the screen go to since plugin API 2.2 (4rtofl/Gasho.GPUI#861), as gasho-web's
//! `plugins/origin.ts` goes there.

use std::collections::BTreeMap;

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_views::{PagePlace, ScreenAction, ViewFor, ViewKey};
use gpui::Context;

use super::super::dialogs::Dialog;
use super::super::{Root, Route};
use super::pages::detail_in;

impl Root {
    /// Goes where a view of `from`'s plugin asks.
    pub(super) fn go_where_asked(&mut self, from: &ViewKey, to: ScreenAction, cx: &mut Context<Self>) {
        match to {
            ScreenAction::OpenSessionPanel {
                machine,
                session_id,
                panel,
                params,
            } => {
                let beside = ViewKey {
                    view_for: ViewFor::Session { machine, session_id },
                    ..from.clone()
                };
                self.open_asked_panel(&beside, panel, params, false, cx);
            }
            ScreenAction::ReplacePage { page, params } => self.replace_plugin_page(&from.plugin, page, params, cx),
            ScreenAction::ReplaceWorktreeView {
                machine,
                path,
                view,
                params,
            } => {
                let here = match self.live_mut().map(|live| &live.route) {
                    Some(Route::PluginTab {
                        machine: on,
                        path: of,
                        view: open,
                    }) => *on == machine && *of == path && open.plugin == from.plugin,
                    _ => false,
                };
                let at = PluginAt {
                    plugin: from.plugin.clone(),
                    id: view,
                    params,
                };
                if here {
                    self.replacing(cx, |root, cx| root.open_asked_tab(machine, path, at, cx));
                } else {
                    self.open_asked_tab(machine, path, at, cx);
                }
            }
            ScreenAction::OpenGasho(name) => self.open_gasho_screen(&name, &from.plugin, cx),
            _ => {}
        }
    }

    /// The page `page` of `plugin` in the place of the one open, with the panel beside it when it is the same page. With
    /// none open, it opens.
    fn replace_plugin_page(
        &mut self,
        plugin: &str,
        page: String,
        params: BTreeMap<String, String>,
        cx: &mut Context<Self>,
    ) {
        let here = self.live_mut().and_then(|live| match (&live.route, live.dialog(cx)) {
            // Asked for in the detail of a plugin, over the screen, it opens.
            (_, Some(dialog)) if detail_in(dialog).is_some() => None,
            (Route::Plugin(place), _) => Some(place).filter(|place| place.plugin == plugin).cloned(),
            _ => None,
        });
        let Some(here) = here else {
            self.open_plugin_page(plugin, page, params, cx);
            return;
        };
        let to = Route::Plugin(PagePlace {
            panel: here.panel.filter(|_| here.page == page),
            plugin: here.plugin,
            page,
            params,
        });
        self.replacing(cx, |root, cx| root.go(to, cx));
        self.sync_plugin_pages(cx);
    }

    /// A screen of Gasho's own by its name, for a view of `plugin`: the plugin's settings (its detail) for "settings" and
    /// for one this app does not know.
    pub(super) fn open_gasho_screen(&mut self, name: &str, plugin: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        live.overlay
            .as_mut(cx)
            .dialog
            .take_if(|dialog| detail_in(dialog).is_some());
        let to = if name == "home" { Route::Home } else { Route::Plugins };
        self.go(to, cx);
        if !matches!(name, "home" | "plugins") {
            self.open_dialog(Dialog::PluginDetail(plugin.to_owned()), cx);
        }
        // The view that asked is not drawn again once it is left.
        self.sync_plugin_pages(cx);
    }
}
