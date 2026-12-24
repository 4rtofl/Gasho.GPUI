// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where a press in a view leads (`target` of plugin API 2.2, 4rtofl/Gasho.GPUI#852), as gasho-web's `destinationOf` and
//! `returnTo`: a page, a panel or a screen of the plugin's, a session, or a screen of Gasho's own.

use std::collections::BTreeMap;

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::{Params, Target};
use gasho_gpui::plugin_views::{PagePanel, PagePlace, ScreenAction, ViewFor, ViewKey};
use gpui::Context;

use super::super::trail::Place;
use super::super::{Root, Route, Screen, SidePanel};
use super::pages;

fn named(params: &Params) -> BTreeMap<String, String> {
    params.iter().cloned().collect()
}

impl Root {
    /// The person pressed what leads to `to` in a view of `from`. What leads to the panel open closes it.
    pub(super) fn go_to_target(&mut self, from: &ViewKey, to: &Target, cx: &mut Context<Self>) {
        let action = match to {
            Target::Panel { .. }
                if self
                    .target_place(from, to)
                    .is_some_and(|place| self.place() == Some(place)) =>
            {
                ScreenAction::ClosePanel
            }
            Target::Page { id, params } => ScreenAction::OpenPage {
                page: id.clone(),
                params: named(params),
            },
            Target::Panel { id, params } => ScreenAction::OpenPanel {
                panel: id.clone(),
                params: named(params),
                replace: false,
            },
            Target::SessionPanel { session, panel, params } => ScreenAction::OpenSessionPanel {
                machine: session.machine.clone(),
                session_id: session.session_id.clone(),
                panel: panel.clone(),
                params: named(params),
            },
            Target::WorktreeView { worktree, view, params } => ScreenAction::OpenWorktreeView {
                machine: worktree.machine.clone(),
                path: worktree.path.clone(),
                view: view.clone(),
                params: named(params),
            },
            Target::Session(session) => {
                self.open_session(&session.machine, &session.session_id, cx);
                return;
            }
            Target::Url(_) => {
                if let Some(url) = to.url() {
                    cx.open_url(url);
                }
                return;
            }
            Target::Gasho(name) => ScreenAction::OpenGasho(name.clone()),
        };
        self.go_to_plugin_place(from, action, cx);
    }

    /// The way back of a view of `from` leads to `to`: over what was gone through, where that is what was open just
    /// before.
    pub(super) fn return_to_target(&mut self, from: &ViewKey, to: &Target, cx: &mut Context<Self>) {
        let place = self.target_place(from, to);
        if !place.is_some_and(|place| self.return_to(&place, cx)) {
            self.go_to_target(from, to, cx);
            return;
        }
        if let SidePanel::Plugin(_) = self.panel {
            self.keys_to_plugin_panel();
        }
        // The view that asked is not drawn again once it is left.
        self.sync_plugin_pages(cx);
        cx.notify();
    }

    /// The place `to` is, seen from a view of `from`: none of what is out of Gasho, or over the screen.
    fn target_place(&self, from: &ViewKey, to: &Target) -> Option<Place> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let at = |id: &str, params: &Params| PluginAt {
            plugin: from.plugin.clone(),
            id: id.to_owned(),
            params: named(params),
        };
        let session = |machine: &str, session_id: &str| Route::Session {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
        };
        let alone = |route: Route| Place::new(route, SidePanel::None);
        Some(match to {
            Target::Page { id, params } => alone(Route::Plugin(PagePlace {
                plugin: from.plugin.clone(),
                page: id.clone(),
                params: named(params),
                panel: None,
            })),
            Target::Panel { id, params } if pages::on_page(from) => match &live.route {
                Route::Plugin(place) => {
                    let panel = PagePanel {
                        id: id.clone(),
                        params: named(params),
                    };
                    alone(Route::Plugin(PagePlace {
                        panel: Some(panel),
                        ..place.clone()
                    }))
                }
                _ => return None,
            },
            Target::Panel { id, params } => match &from.view_for {
                ViewFor::Session { machine, session_id } => {
                    Place::new(session(machine, session_id), SidePanel::Plugin(at(id, params)))
                }
                _ => return None,
            },
            Target::SessionPanel {
                session: of,
                panel,
                params,
            } => Place::new(
                session(&of.machine, &of.session_id),
                SidePanel::Plugin(at(panel, params)),
            ),
            Target::WorktreeView { worktree, view, params } => alone(Route::PluginTab {
                machine: worktree.machine.clone(),
                path: worktree.path.clone(),
                view: at(view, params),
            }),
            Target::Session(of) => alone(session(&of.machine, &of.session_id)),
            Target::Gasho(name) if name == "home" => alone(Route::Home),
            Target::Gasho(name) if name == "plugins" => alone(Route::Plugins),
            Target::Gasho(_) | Target::Url(_) => return None,
        })
    }
}
