// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where a press in a view leads (`target` of plugin API 2.2, 4rtofl/Gasho.GPUI#852), as gasho-web's `destinationOf` and
//! `returnTo`: a page, a panel or a screen of the plugin's, a session, or a screen of Gasho's own.

use std::collections::BTreeMap;
use std::rc::Rc;

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::{Params, Target};
use gasho_gpui::plugin_views::{PagePanel, PagePlace, SESSION_HEADER, ScreenAction, ViewFor, ViewKey};
use gpui::{App, Context, WeakEntity};

use super::super::plugin_tree_view::OnScreen;
use super::super::trail::Place;
use super::super::{Root, Route, Screen, SidePanel};
use super::pages;

fn named(params: &Params) -> BTreeMap<String, String> {
    params.iter().cloned().collect()
}

/// Whether what is `open` has all the arguments `wanted`.
fn holds(open: &BTreeMap<String, String>, wanted: &BTreeMap<String, String>) -> bool {
    wanted.iter().all(|(name, value)| open.get(name) == Some(value))
}

fn is_open(open: &PluginAt, wanted: &PluginAt) -> bool {
    (&open.plugin, &open.id) == (&wanted.plugin, &wanted.id) && holds(&open.params, &wanted.params)
}

/// What tells a view of `key` whether what a target names is on the screen.
pub(super) fn on_screen(root: WeakEntity<Root>, key: ViewKey) -> OnScreen {
    Rc::new(move |to, cx: &App| (root.upgrade()).is_some_and(|root| root.read(cx).is_on_screen(&key, to)))
}

impl Root {
    /// The person pressed what leads to `to` in a view of `from`. Beside a page, what leads to the panel open closes it,
    /// and another panel takes its place, with no step to go back. Beside a session, nothing closes: what is open already
    /// takes no step more, and neither does what a button in the session's header opens in the place of another panel.
    pub(super) fn go_to_target(&mut self, from: &ViewKey, to: &Target, cx: &mut Context<Self>) {
        let here = self.is_on_screen(from, to);
        let in_place = match to {
            Target::Panel { .. } if pages::on_page(from) => {
                if here {
                    self.leave_page_panel(from, cx);
                    return;
                }
                // It takes the place of another by itself ([`Self::open_page_panel`]).
                false
            }
            Target::Panel { .. } | Target::SessionPanel { .. } => {
                here || (from.slot == SESSION_HEADER && self.is_panel_beside(from, to))
            }
            _ => false,
        };
        if in_place {
            self.replacing(cx, |root, cx| root.open_target(from, to, cx));
        } else {
            self.open_target(from, to, cx);
        }
    }

    /// Whether a panel, whichever, is open beside the session whose panel `to` names.
    fn is_panel_beside(&self, from: &ViewKey, to: &Target) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        self.panel != SidePanel::None
            && self
                .target_place(from, to)
                .is_some_and(|(route, _)| live.route == route)
    }

    /// Opens what `to` names, seen from a view of `from`.
    fn open_target(&mut self, from: &ViewKey, to: &Target, cx: &mut Context<Self>) {
        let action = match to {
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
                self.open_asked_session(session, cx);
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
    /// before; else it opens there, a step on, and never closes what is open.
    pub(super) fn return_to_target(&mut self, from: &ViewKey, to: &Target, cx: &mut Context<Self>) {
        let place = (self.target_place(from, to)).map(|(route, panel)| Place::new(route, panel));
        if !place.is_some_and(|place| self.return_to(&place, cx)) {
            match to {
                Target::Panel { id, params } if pages::on_page(from) => {
                    self.return_to_page_panel(from, id.clone(), named(params), cx);
                }
                _ => self.open_target(from, to, cx),
            }
            return;
        }
        self.leave_plugin_detail(cx);
        if let SidePanel::Plugin(_) = self.panel {
            self.keys_to_plugin_panel();
        }
        // The view that asked is not drawn again once it is left.
        self.sync_plugin_pages(cx);
        cx.notify();
    }

    /// Whether what `to` names, seen from a view of `from`, is on the screen: with all the arguments it has, whatever more
    /// was opened with it, or beside it.
    fn is_on_screen(&self, from: &ViewKey, to: &Target) -> bool {
        let (Screen::Connected(live), Some((route, panel))) = (&self.screen, self.target_place(from, to)) else {
            return false;
        };
        let routed = match (&live.route, &route) {
            (Route::Plugin(open), Route::Plugin(wanted)) => {
                let beside = wanted.panel.as_ref().is_none_or(|wanted| {
                    (open.panel.as_ref())
                        .is_some_and(|open| open.id == wanted.id && holds(&open.params, &wanted.params))
                });
                (&open.plugin, &open.page) == (&wanted.plugin, &wanted.page)
                    && holds(&open.params, &wanted.params)
                    && beside
            }
            (
                Route::PluginTab { machine, path, view },
                Route::PluginTab {
                    machine: on,
                    path: at,
                    view: wanted,
                },
            ) => machine == on && path == at && is_open(view, wanted),
            (open, wanted) => open == wanted,
        };
        routed
            && match (&self.panel, &panel) {
                (_, SidePanel::None) => true,
                (SidePanel::Plugin(open), SidePanel::Plugin(wanted)) => is_open(open, wanted),
                (open, wanted) => open == wanted,
            }
    }

    /// The screen changed: the views that lead somewhere are drawn again as it is another, which may be there.
    pub(in crate::ui) fn tell_plugin_views_where(&mut self, cx: &mut Context<Self>) {
        let now = self.place();
        let Some(live) = self.live_mut() else { return };
        if live.plugin_views.shown_at == now {
            return;
        }
        live.plugin_views.shown_at = now;
        for view in live.plugin_views.all() {
            if view.read(cx).leads() {
                view.update(cx, |_, cx| cx.notify());
            }
        }
    }

    /// The place `to` is, seen from a view of `from`: none of what is out of Gasho, or over the screen.
    fn target_place(&self, from: &ViewKey, to: &Target) -> Option<(Route, SidePanel)> {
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
        let alone = |route: Route| (route, SidePanel::None);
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
                    (session(machine, session_id), SidePanel::Plugin(at(id, params)))
                }
                _ => return None,
            },
            Target::SessionPanel {
                session: of,
                panel,
                params,
            } => (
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
