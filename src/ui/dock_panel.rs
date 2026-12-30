// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

mod view;

use std::borrow::Cow;

pub(super) use view::DockView;

use gasho_gpui::{
    file_router::{FileKey, FileSource},
    file_text::{base_name, parent_path},
    i18n,
    state::{ClientToHub, HubToClient},
};
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Context, Div, ElementId, FontWeight, SharedString, Stateful, Window, div,
    hsla, prelude::*, px,
};

use super::anim::{GroupHoverExt, HoverColorsExt, Hovered};
use super::file_reads::Reader;
use super::icons::icon;
use super::sidebar::TopBar;
use super::theme::{
    BACKGROUND, FOREGROUND, HIGHLIGHT, MUTED_FG, RADIUS_LG, RADIUS_MD, TwShadow, TwText, border, border_hover, shadow,
};
use super::touch::ScrollsAcross as _;
use super::{Link, Root, Route, Screen, SidePanel, files_panel, graph_panel, resize_edge, terminal, tooltip, trial};

pub(super) const MIN_WIDTH: f32 = 380.;
/// The text of a panel when the Gasho server said no more of why it could not read it (gasho-web's store).
const UNREAD: &str = "common-not-loaded";
/// The text of a panel when it is read while the app is not connected to the Gasho server (gasho-web's store).
pub(super) const UNCONNECTED: &str = "common-not-connected";
pub(super) const MAX_WIDTH: f32 = 620.;
/// What the panel leaves the conversation beside it, at the least, for it to be read.
const CONVERSATION_WIDTH: f32 = 360.;
/// What the panel leaves of the conversation at the left as it lies over it.
pub(super) const CONVERSATION_MIN: f32 = 140.;
/// The panel's width when none was given, of the window's.
const DEFAULT_SHARE: f32 = 0.4;
/// The shadow of the panel lying over the conversation (`shadow-2xl shadow-black/50`).
pub(super) fn overlay_shadow() -> Vec<BoxShadow> {
    TwShadow::Xl2.colored(shadow(hsla(0., 0., 0., 0.5)))
}

/// How the panel beside the conversation is laid out.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dock {
    pub(super) width: f32,
    /// Over the conversation, rather than beside it: the window leaves too little room for both.
    pub(super) overlay: bool,
}

fn panel_is_overlay(room: f32) -> bool {
    room < CONVERSATION_WIDTH + MIN_WIDTH
}

/// `panel`, laid out as `layout`, as low as under the row of the tabs, beside a page that has none: under the window's
/// buttons ([`super::window_controls`]). What is over it is empty but for a line where the row has its own.
pub(super) fn lowered(panel: AnyElement, layout: Dock) -> AnyElement {
    let above = div()
        .debug_selector(|| "over-panel".into())
        .flex_none()
        .w_full()
        .h(px(super::session_tabs::ROW))
        .border_b_1()
        .border_color(border());
    // Over the page, the page is seen in it, and tells what of it is empty.
    let above = if layout.overlay {
        above
    } else {
        above.child(super::window_controls::drags(
            div().absolute().inset_0(),
            "over-panel-drag",
        ))
    };
    div()
        .when(layout.overlay, |b| b.absolute().right_0().top_0())
        .flex_none()
        .h_full()
        .w(px(layout.width))
        .flex()
        .flex_col()
        .child(above.relative())
        .child(div().relative().flex_1().min_h_0().child(panel))
        .into_any_element()
}

/// `width` as a panel `most` wide at the most takes it in `room` (the window but the sidebar), as gasho-web's
/// `clampPanelWidth`: a whole number of px, narrower where the room leaves the conversation too little.
pub(super) fn clamp_panel_width(width: f32, room: f32, most: f32) -> f32 {
    let max = if panel_is_overlay(room) {
        (room - CONVERSATION_MIN).max(MIN_WIDTH)
    } else {
        room - CONVERSATION_WIDTH
    };
    let max = max.min(most).min(room.max(0.));
    width.round().clamp(MIN_WIDTH.min(max), max)
}

/// The panel's width when none was given, as gasho-web's `defaultPanelWidth`: 40% of the window.
fn default_width(window_width: f32) -> f32 {
    window_width * DEFAULT_SHARE
}

impl SidePanel {
    /// The session it shows, of one other than the open session.
    fn session(&self) -> Option<&str> {
        match self {
            Self::Subtask { session_id } => Some(session_id),
            _ => None,
        }
    }
}

impl Root {
    pub(super) fn panel_session(&self) -> Option<(&str, &str)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let Route::Session { machine, session_id } = &live.route else {
            return None;
        };
        live.detail.as_ref()?;
        Some((machine, session_id))
    }

    /// The panel takes the conversation's place rather than sitting beside it: the window is narrow (as gasho-web on
    /// a phone). It follows the window's width while open, so widening the window puts it beside the conversation.
    pub(super) fn panel_alone(&self) -> bool {
        self.sidebar.narrow && self.panel != SidePanel::None && self.panel_session().is_some()
    }

    /// Whether the keys are pressed in the panel beside the conversation.
    pub(super) fn in_docked_panel(&self, window: &Window, cx: &App) -> bool {
        !self.sidebar.narrow
            && self.panel != SidePanel::None
            && self.panel_session().is_some()
            && self.dock.read(cx).focus.contains_focused(window, cx)
    }

    pub(super) fn open_graph(&mut self, repo: Option<String>, cx: &mut Context<Self>) {
        let repo = repo.or_else(|| {
            let Screen::Connected(live) = &self.screen else {
                return None;
            };
            live.open_session()?.1.repos.first().map(|repo| repo.path.clone())
        });
        self.open_panel(SidePanel::Graph { repo }, cx);
    }

    pub(super) fn open_panel(&mut self, panel: SidePanel, cx: &mut Context<Self>) {
        if self.panel_session().is_none() {
            return;
        }
        #[cfg(feature = "canary")]
        if panel == SidePanel::Browser && !super::browser_panel::offered() {
            return;
        }
        let from = self.place();
        if self.panel != panel {
            if self.panel == SidePanel::Terminal {
                self.detach_terminal(cx);
            }
            #[cfg(feature = "canary")]
            if self.panel == SidePanel::Browser {
                self.browser_left(cx);
            }
            self.panel = panel;
            let graph = self.graph_key();
            self.dock.update(cx, |dock, _| dock.graph.open(graph));
            self.panel_file_changed(cx);
        }
        self.passed(from);
        self.reload_panel(cx);
    }

    /// Which graph the panel shows: of the session open, and of the repository picked in its folder.
    fn graph_key(&self) -> Option<(String, String, Option<String>)> {
        let SidePanel::Graph { repo } = &self.panel else {
            return None;
        };
        let (machine, session_id) = self.panel_session()?;
        Some((machine.to_owned(), session_id.to_owned(), repo.clone()))
    }

    pub(super) fn close_panel(&mut self, cx: &mut Context<Self>) {
        if self.panel != SidePanel::None {
            self.detach_terminal(cx);
            #[cfg(feature = "canary")]
            if self.panel == SidePanel::Browser {
                self.browser_left(cx);
            }
            self.panel = SidePanel::None;
            self.panel_edge.cancel();
            self.dock.update(cx, |dock, _| dock.graph.open(None));
            self.panel_file_changed(cx);
            cx.notify();
        }
    }

    pub(super) fn reload_panel(&mut self, cx: &mut Context<Self>) {
        let Some((machine, session_id)) = self.panel_session() else {
            return;
        };
        let machine = machine.to_owned();
        let session_id = session_id.to_owned();
        match &self.panel {
            SidePanel::None => return,
            SidePanel::Terminal => {
                self.sync_terminal(cx);
                cx.notify();
                return;
            }
            #[cfg(feature = "canary")]
            SidePanel::Browser => {
                self.reload_browser(cx);
                cx.notify();
                return;
            }
            // Its view is opened as the screen is told of the panel, and asked for by itself.
            SidePanel::Plugin(_) | SidePanel::Subtask { .. } => {
                cx.notify();
                return;
            }
            SidePanel::Graph { .. } | SidePanel::Folder { .. } | SidePanel::File { .. } => {}
        }
        let dock = self.dock.clone();
        if dock.update(cx, |dock, _| *dock.reading(&self.panel).0) {
            return;
        }
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
            && !live.panel_machine_connected()
        {
            // As gasho-web, nothing is read from an offline working server: the panel says it is offline.
            return;
        }
        let key = |path: &str| FileKey {
            machine: machine.clone(),
            session_id: session_id.clone(),
            path: path.to_owned(),
        };
        let result = match &self.panel {
            SidePanel::Folder { path } => self.read_source(FileSource::Folder(key(path)), None, Reader::Panel),
            SidePanel::File { path } => {
                let source = FileSource::File(key(path));
                let encoding = trial::file_encoding(self, cx);
                self.read_source(source, encoding.as_deref(), Reader::Panel)
            }
            SidePanel::Graph { repo } => self.send_online(&ClientToHub::GitGraphGet {
                machine,
                session_id,
                repo: repo.clone(),
            }),
            _ => return,
        };
        dock.update(cx, |dock, _| {
            let (loading, error) = dock.reading(&self.panel);
            *loading = result.is_ok();
            *error = result.err();
        });
        self.request_panel_images();
        cx.notify();
    }

    pub(super) fn panel_connection_lost(&mut self, cx: &mut Context<Self>) {
        self.terminal_disconnected(cx);
        self.dock.update(cx, |dock, _| {
            if std::mem::take(&mut dock.graph.loading) {
                dock.graph.error = Some(i18n::text(UNCONNECTED).into());
            }
            if std::mem::take(&mut dock.files.loading) {
                dock.files.error = Some(i18n::text(UNCONNECTED).into());
            }
        });
        self.panel_file_connection_lost(cx);
        #[cfg(feature = "canary")]
        self.browser_disconnected(cx);
    }

    /// The graph is no longer awaited, as the working server went offline; the files are in [`Self::files_lost_with`].
    pub(super) fn stop_panel_loads(&self, cx: &mut App) {
        self.dock.update(cx, |dock, _| dock.graph.loading = false);
    }

    pub(super) fn panel_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        let Some((current_machine, current_session)) = self.panel_session() else {
            return;
        };
        match message {
            HubToClient::GitGraph {
                machine,
                session_id,
                repo,
                graph,
                error,
            } if machine == current_machine
                && session_id == current_session
                && matches!(&self.panel, SidePanel::Graph { repo: current } if *current == repo) =>
            {
                self.dock.update(cx, |dock, _| {
                    dock.graph.loading = false;
                    if let Some(graph) = graph {
                        dock.graph.show(graph);
                        dock.graph.error = None;
                    } else {
                        dock.graph.error = Some(error.unwrap_or_else(|| i18n::text(UNREAD).into()));
                    }
                });
            }
            HubToClient::Dir {
                machine,
                session_id,
                path,
                dir,
                error,
            } if machine == current_machine
                && session_id == current_session
                && matches!(&self.panel, SidePanel::Folder { path: current } if *current == path) =>
            {
                self.dock.update(cx, |dock, _| {
                    dock.files.loading = false;
                    if let Some(mut dir) = dir {
                        // Folders first, as gasho-web lists them; sorted here rather than each time the list is drawn.
                        dir.entries.sort_by_key(|entry| entry.kind != "dir");
                        dock.panel_folder_received(dir);
                        dock.files.error = None;
                    } else {
                        // What was read before stays, with the error (gasho-web's store).
                        dock.files.error = Some(error.unwrap_or_else(|| i18n::text(UNREAD).into()));
                    }
                });
            }
            HubToClient::Dir {
                machine,
                session_id,
                path,
                dir: Some(dir),
                ..
            } if machine == current_machine
                && session_id == current_session
                && matches!(&self.panel, SidePanel::File { path: current } if parent_path(current) == path) =>
            {
                self.dock
                    .update(cx, |dock, _| dock.panel_images_received(path, dir.entries));
            }
            HubToClient::File {
                machine,
                session_id,
                path,
                file,
                error,
            } if machine == current_machine
                && session_id == current_session
                && matches!(&self.panel, SidePanel::File { path: current } if *current == path) =>
            {
                if trial::file_answer_passed_over(self, file.as_ref(), cx) {
                    return;
                }
                self.dock.update(cx, |dock, _| {
                    dock.files.loading = false;
                    dock.files.error = match &file {
                        Some(_) => None,
                        None => Some(error.unwrap_or_else(|| i18n::text(UNREAD).into())),
                    };
                });
                if let Some(file) = file {
                    self.panel_file_received(file, cx);
                }
            }
            _ => return,
        }
        self.panel_shows(cx);
    }

    /// The panel in the conversation's place, while the window is narrow; closing it shows the conversation again.
    pub(super) fn alone_panel(&self, view: &DockView, width: f32, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.panel_alone() {
            return None;
        }
        let body = self.panel_body(view, true, width, cx)?;
        Some(
            div()
                .flex()
                .flex_col()
                .size_full()
                .bg(BACKGROUND())
                .child(body)
                .into_any_element(),
        )
    }

    /// The files or the Git graph; `alone`, the top bar has its heading, with the button back to the conversation.
    fn panel_body(&self, view: &DockView, alone: bool, width: f32, cx: &Context<Self>) -> Option<AnyElement> {
        let (machine, session_id) = self.panel_session()?;
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live.detail.as_ref()?;
        let layer = &self.parts.dock_motion;
        let body = match (
            &self.panel,
            live.machines
                .session(machine, self.panel.session().unwrap_or(session_id)),
        ) {
            (SidePanel::None, _) => return None,
            (SidePanel::Terminal, _) => terminal::render(view, alone, cx),
            // It is drawn anew with the panel, as the terminal is.
            #[cfg(feature = "canary")]
            (SidePanel::Browser, _) => view.browser.clone().into_any_element(),
            (SidePanel::Graph { repo }, Some((machine, session))) => graph_panel::render(
                session,
                machine.connected && matches!(live.link, Link::Online),
                (!machine.connected)
                    .then(|| i18n::text_with("common-is-offline", [("name", machine.name.as_str().into())])),
                repo.as_deref(),
                &view.graph,
                width,
                alone,
                layer,
                cx,
            )
            .into_any_element(),
            (SidePanel::Folder { .. } | SidePanel::File { .. }, Some(_)) => {
                files_panel::render(self, &view.files, detail, alone, width, layer, cx)
            }
            (SidePanel::Plugin(at), Some(_)) => trial::plugin_panel(self, at, alone, cx),
            (SidePanel::Subtask { .. }, Some(subtask)) => trial::subtask_panel(self, live, subtask, alone, layer, cx),
            // gasho-web's `Missing` of the graph and of the files: why, in place of what the panel shows.
            (panel, None) => {
                let name = live
                    .machines
                    .list
                    .iter()
                    .find(|m| m.id == machine)
                    .map(|m| m.name.as_str());
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .when(!alone, |b| b.child(self.not_found_heading(panel, cx).beside(cx)))
                    .child(
                        div()
                            .debug_selector(|| "panel-not-found".into())
                            .px_4()
                            .py_4()
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .child(session_not_found(live.machines.received, name)),
                    )
                    .into_any_element()
            }
        };
        Some(body)
    }

    /// The panel's width in `room`: the one its edge is dragged to, or was given, or 40% of the window.
    pub(super) fn panel_width_in(&self, room: f32, cx: &App) -> f32 {
        self.panel_width_with(trial::panel_extra(self, self.dock.read(cx), cx), room)
    }

    /// [`Self::panel_width_in`] of a panel `extra` wider for what it has beside what it shows ([`trial::panel_extra`]).
    fn panel_width_with(&self, extra: f32, room: f32) -> f32 {
        let width = self.panel_edge.dragged().unwrap_or_else(|| {
            let given = self.panel_width;
            given.unwrap_or_else(|| default_width(self.sidebar.window_width)) + extra
        });
        self.fit_panel_width(width, room)
    }

    /// `width` as the panel open takes it in `room`.
    pub(super) fn fit_panel_width(&self, width: f32, room: f32) -> f32 {
        clamp_panel_width(width, room, trial::panel_max_width(self))
    }

    /// Writes the width the panel was given into `gpui.json`; none, as it was not given one.
    pub(super) fn keep_panel_width(&mut self) {
        let width = self.panel_width.map(|w| w as u16);
        if let Err(e) = self.save_config(|saved| saved.panel_width = width) {
            self.notice = Some(i18n::text_with("files-panel-width-not-kept", [("error", e.into())]).into());
        }
    }

    /// How the panel beside the conversation is laid out in `room`, while one is open beside it: the window is wide.
    pub(super) fn dock_layout(&self, room: f32, cx: &App) -> Option<Dock> {
        let dock = self.dock.read(cx);
        let extra = trial::panel_extra(self, dock, cx);
        self.dock_as(trial::panel_is_full(self, dock, cx), extra, room)
    }

    /// [`Self::dock_layout`] of a panel that takes the conversation's place if `full`, and is `extra` wider if not.
    pub(super) fn dock_as(&self, full: bool, extra: f32, room: f32) -> Option<Dock> {
        (!self.sidebar.narrow && self.panel != SidePanel::None && self.panel_session().is_some()).then(|| {
            if full {
                Dock {
                    width: room,
                    overlay: true,
                }
            } else {
                self.dock_with(extra, room)
            }
        })
    }

    /// How a panel is laid out in `room`, beside what it opened from.
    pub(super) fn dock_in(&self, room: f32, cx: &App) -> Dock {
        self.dock_with(trial::panel_extra(self, self.dock.read(cx), cx), room)
    }

    fn dock_with(&self, extra: f32, room: f32) -> Dock {
        Dock {
            width: self.panel_width_with(extra, room),
            overlay: panel_is_overlay(room),
        }
    }

    /// The panel beside the conversation, filling the place [`Self::dock_layout`] lays out for it in `room`.
    pub(super) fn docked_panel(
        &self,
        view: &DockView,
        room: f32,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let full = trial::panel_is_full(self, view, cx);
        let Dock { width, overlay } = self.dock_as(full, trial::panel_extra(self, view, cx), room)?;
        let body = self.panel_body(view, false, width, cx)?;
        Some(
            div()
                .debug_selector(|| "dock".into())
                .relative()
                .when(overlay, |b| b.occlude())
                .when(overlay && !full, |b| b.shadow(overlay_shadow()))
                .flex()
                .flex_col()
                .size_full()
                .when(!full, |b| b.border_l_1().border_color(border()))
                .bg(BACKGROUND())
                .child(
                    div()
                        .debug_selector(|| "dock-body".into())
                        .track_focus(&view.focus)
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(body),
                )
                .when(!full, |b| {
                    b.child(resize_edge::render(resize_edge::Pane::Panel, self, window, cx))
                })
                .into_any_element(),
        )
    }
}

/// A small bordered button of a panel's heading, and of what a panel or an image's viewer shows, as gasho-web's
/// `PANEL_BUTTON` (`inline-flex items-center gap-1.5 rounded-lg border border-border px-2.5 py-1 text-xs
/// hover:border-border-hover disabled:opacity-50`): 26px high, a line of `text-xs` in its border. Its border takes
/// `border-hover` under the pointer even where it cannot be pressed, as gasho-web's `hover:` does on a disabled button.
/// Its text takes the color of what it is in, as gasho-web's does, unless it is given one.
pub(super) fn panel_button(id: impl Into<ElementId>, enabled: bool) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .px(px(10.))
        .py_1()
        .flex()
        .flex_none()
        .whitespace_nowrap()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tw_text_xs()
        .hover_now(|b| b.border_color(border_hover()))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
}

/// What heads a panel (gasho-web's `SidePanel`'s `title`, `subtitle` and `actions`): beside the conversation, atop the
/// panel ([`Heading::beside`]); in its place, in the top bar ([`Heading::in_top_bar`]).
pub(super) struct Heading {
    pub(super) title: SharedString,
    pub(super) subtitle: Option<SharedString>,
    /// The buttons, which the heading lines up 6px apart (`gap-1.5`).
    pub(super) actions: Vec<AnyElement>,
    /// What a plugin's view heads its panel with, in the place of them all.
    pub(super) own: Option<OwnHead>,
}

/// The heading a plugin's view gives its panel (the trial feature wasm-plugins).
#[cfg_attr(not(feature = "canary"), allow(dead_code))]
pub(super) struct OwnHead {
    pub(super) head: AnyElement,
    /// There is a way back inside the panel: the one out of it is then a ×, not a second arrow beside it.
    pub(super) back: bool,
}

impl Heading {
    /// The heading atop the panel beside the conversation, as gasho-web's `SidePanel`'s `header` when `docked`: the
    /// title over what is said under it, the buttons, and × closing the panel.
    pub(super) fn beside(self, cx: &Context<Root>) -> AnyElement {
        // Beside the session, it is under the row of the tabs, or as low ([`lowered`]), where the window has its buttons
        // at its top right.
        self.beside_closing(false, cx.listener(|this, _, _, cx| this.close_panel(cx)))
    }

    /// As [`Self::beside`], × doing `close`. `at_top`: it lies at the window's top right, and ends where the window's
    /// buttons begin ([`super::window_controls`]).
    pub(super) fn beside_closing(
        self,
        at_top: bool,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        div()
            .debug_selector(|| "panel-heading".into())
            .flex_none()
            .flex()
            .items_start()
            .gap_2()
            .px_4()
            .when(at_top && super::window_controls::shown(), |b| {
                b.pr(px(super::window_controls::WIDTH + 16.))
            })
            .py_3()
            .border_b_1()
            .border_color(border())
            .map(|b| match self.own {
                Some(own) => b.child(own.head),
                None => b
                    .child(
                        div().min_w_0().flex_1().child(beside_title(self.title)).children(
                            self.subtitle
                                .map(|subtitle| div().truncate().tw_text_xs().text_color(MUTED_FG()).child(subtitle)),
                        ),
                    )
                    .when(!self.actions.is_empty(), |b| {
                        b.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(px(6.))
                                .children(self.actions),
                        )
                    }),
            })
            .child(
                div()
                    .id("panel-close")
                    .debug_selector(|| "panel-close".into())
                    .flex_none()
                    .mr(px(-4.))
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .cursor_pointer()
                    .tooltip(tooltip::text(i18n::text("common-close-esc")))
                    .hover_group("panel-close")
                    .hover_now(|b| b.bg(HIGHLIGHT()))
                    .child(
                        icon("x", 16., MUTED_FG()).group_hover_now("panel-close", |icon| icon.text_color(FOREGROUND())),
                    )
                    .on_click(close),
            )
            .into_any_element()
    }

    /// The heading in the top bar of a narrow window, as gasho-web's `SidePanel` puts it there (`PanelBarContext`):
    /// the button back to the conversation, the title over what is said under it, and the buttons, which scroll
    /// sideways when they do not fit beside a few characters of the title.
    fn in_top_bar(self, cx: &Context<Root>) -> TopBar {
        self.in_top_bar_back(
            i18n::text("files-back-to-session"),
            cx.listener(|this, _, _, cx| this.close_panel(cx)),
        )
    }

    /// As [`Self::in_top_bar`], the button back, whose tooltip is `back`, doing `close`.
    pub(super) fn in_top_bar_back(
        self,
        back: Cow<'static, str>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> TopBar {
        let grows = self.own.is_some();
        let out = if self.own.as_ref().is_some_and(|own| own.back) {
            "x"
        } else {
            "arrow-left"
        };
        let heading = div()
            .debug_selector(|| "top-bar-panel".into())
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .child(
                super::window_controls::holds(div().id("top-bar-back"))
                    .debug_selector(|| "top-bar-back".into())
                    .flex_none()
                    .ml(px(-4.))
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_LG))
                    .cursor_pointer()
                    .tooltip(tooltip::text(back))
                    .hover_group("top-bar-back")
                    .hover_now(|b| b.bg(HIGHLIGHT()))
                    .child(
                        icon(out, 16., MUTED_FG())
                            .group_hover_now("top-bar-back", |icon| icon.text_color(FOREGROUND())),
                    )
                    .on_click(close),
            )
            .map(|b| match self.own {
                Some(own) => b.child(
                    super::window_controls::holds(div().id("top-bar-head"))
                        .flex_1()
                        .min_w_0()
                        .child(own.head),
                ),
                None => b
                    .child(
                        div()
                            .debug_selector(|| "top-bar-title".into())
                            .flex_1()
                            .min_w(px(64.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.))
                                    .line_height(px(14. * 1.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.title),
                            )
                            .children(self.subtitle.map(|subtitle| {
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .line_height(px(11. * 1.25))
                                    .text_color(MUTED_FG())
                                    .child(subtitle)
                            })),
                    )
                    .when(!self.actions.is_empty(), |b| {
                        b.child(
                            super::window_controls::holds(div().id("top-bar-actions"))
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap(px(6.))
                                .scroll_across()
                                .whitespace_nowrap()
                                .children(self.actions),
                        )
                    }),
            })
            .into_any_element();
        TopBar::Panel { heading, grows }
    }
}

/// The title atop the panel beside the conversation (`truncate text-base font-semibold tracking-tight`): gpui spaces no
/// letters, so its letters keep the font's spacing.
fn beside_title(title: SharedString) -> gpui::Div {
    div()
        .debug_selector(|| "panel-title".into())
        .truncate()
        .tw_text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

impl Root {
    /// The heading of the panel that takes the conversation's place, for the top bar.
    pub(super) fn panel_bar(&self, cx: &Context<Self>) -> Option<TopBar> {
        let (machine, session_id) = self.panel_session()?;
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (view, layer) = (self.dock.read(cx), &self.parts.root_motion);
        let session = live
            .machines
            .session(machine, self.panel.session().unwrap_or(session_id));
        let heading = match (&self.panel, session) {
            (SidePanel::None, _) => return None,
            (SidePanel::Terminal, _) => terminal::heading(view, cx),
            // It has a bar of its own.
            #[cfg(feature = "canary")]
            (SidePanel::Browser, _) => return None,
            (SidePanel::Graph { repo }, Some((machine, session))) => graph_panel::heading(
                session,
                machine.connected && matches!(live.link, Link::Online),
                repo.as_deref(),
                &view.graph,
                layer,
                cx,
            ),
            (SidePanel::Folder { .. } | SidePanel::File { .. }, Some(_)) => {
                files_panel::heading(self, &view.files, layer, cx)?
            }
            (SidePanel::Plugin(at), Some(_)) => trial::plugin_panel_heading(self, at, cx),
            (SidePanel::Subtask { .. }, Some((machine, session))) => trial::subtask_heading(live, machine, session, cx),
            (panel, None) => self.not_found_heading(panel, cx),
        };
        Some(heading.in_top_bar(cx))
    }

    fn not_found_heading(&self, panel: &SidePanel, cx: &App) -> Heading {
        match panel {
            SidePanel::Plugin(at) => trial::plugin_panel_heading(self, at, cx),
            _ => not_found_heading(panel),
        }
    }
}

/// The heading of the graph or the files of a session not found: their title only (gasho-web's `Missing`).
fn not_found_heading(panel: &SidePanel) -> Heading {
    let title = match panel {
        SidePanel::Folder { .. } => i18n::text("files-title").into(),
        SidePanel::File { path } => base_name(path).to_owned().into(),
        SidePanel::Subtask { .. } => i18n::text("conversation-subtasks").into(),
        _ => i18n::text("graph-title").into(),
    };
    Heading {
        title,
        subtitle: None,
        actions: Vec::new(),
        own: None,
    }
}

/// What the graph or the files of a session not found say (gasho-web's `GraphPanel` and `Missing`): 「読み込み中…」
/// until the Gasho server's first snapshot (`synced`), then why, by the name of its working server, `machine`, where
/// it is known.
fn session_not_found(received: bool, machine: Option<&str>) -> String {
    match machine {
        _ if !received => i18n::text("common-loading").into(),
        Some(machine) => i18n::text_with("files-session-not-found", [("name", machine.into())]),
        None => i18n::text("files-session-not-found-unnamed").into(),
    }
}

#[cfg(all(test, target_os = "linux"))]
mod view_tests;

#[cfg(test)]
mod tests {
    use super::*;

    // gasho-web's `PANEL_BUTTON` is `rounded-lg`. Its height and its sides are measured where the panels draw it.
    #[test]
    fn a_panel_button_is_rounded_lg() {
        let mut button = panel_button("button", false);
        let radii = &button.style().corner_radii;
        let lg = Some(px(RADIUS_LG).into());
        assert_eq!(
            [radii.top_left, radii.top_right, radii.bottom_right, radii.bottom_left],
            [lg; 4]
        );
    }

    #[test]
    fn panel_width_fits_the_room_in_both_layouts() {
        assert_eq!(clamp_panel_width(620., 600., MAX_WIDTH), 460.);
        assert_eq!(clamp_panel_width(620., 800., MAX_WIDTH), 440.);
        assert_eq!(clamp_panel_width(700., 1200., MAX_WIDTH), 620.);
    }

    // gasho-web's `SidePanel`'s `h2`: `text-base font-semibold`, on text-base's lines of 24px (which its tests measure).
    #[test]
    fn the_title_beside_the_conversation_is_semibold_text_base() {
        let mut title = beside_title("ファイル".into());
        let text = &title.style().text;
        assert_eq!(text.font_weight, Some(FontWeight::SEMIBOLD));
        assert_eq!(text.font_size, Some(gpui::rems(1.).into()));
    }

    // gasho-web's `GraphPanel` without its session: 「読み込み中…」 before the Gasho server's first snapshot (`synced`),
    // then why it is not found, by its working server's name where it is known.
    #[test]
    fn the_graph_of_a_session_not_found_says_why_once_the_machines_are_known() {
        assert_eq!(session_not_found(false, Some("box")), "読み込み中…");
        assert_eq!(
            session_not_found(true, Some("box")),
            "このセッションは見つかりません。終了したか、box の gasho-daemon が接続していません。"
        );
        assert_eq!(
            session_not_found(true, None),
            "このセッションは見つかりません。終了したか、この working server の gasho-daemon が接続していません。"
        );
    }

    // gasho-web's `Missing`: a panel of a session not found keeps its title (「ファイル」 for a folder, a file's name),
    // without what is said under it and the buttons.
    #[test]
    fn a_panel_of_a_session_not_found_keeps_its_title_only() {
        let file = not_found_heading(&SidePanel::File {
            path: "docs/a.md".into(),
        });
        assert_eq!(
            (file.title.as_ref(), file.subtitle, file.actions.len()),
            ("a.md", None, 0)
        );
        let folder = not_found_heading(&SidePanel::Folder { path: "docs".into() });
        assert_eq!(folder.title.as_ref(), "ファイル");
        let graph = not_found_heading(&SidePanel::Graph { repo: None });
        assert_eq!(graph.title.as_ref(), "ブランチグラフ");
    }

    #[test]
    fn panel_minimum_yields_to_a_window_narrower_than_the_panel() {
        assert_eq!(clamp_panel_width(420., 300., MAX_WIDTH), 300.);
        assert_eq!(clamp_panel_width(300., 800., MAX_WIDTH), 380.);
    }
}
