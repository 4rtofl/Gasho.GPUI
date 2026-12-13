use gasho_gpui::{
    file_text::parent_path,
    state::{ClientToHub, HubToClient},
};
use gpui::{
    AnyElement, AnyView, Context, CursorStyle, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Stateful, Window, div,
    prelude::*, px, rgb, rgba,
};

use super::anim::{HoverColorsExt, Hovered};
use super::icons::icon;
use super::theme::{BACKGROUND, FOREGROUND, MUTED_FG, TwText, border};
use super::{Link, Root, Route, Screen, SidePanel, files_panel, graph_panel};

pub(super) const DEFAULT_WIDTH: f32 = 420.;
const MIN_WIDTH: f32 = 380.;
const MAX_WIDTH: f32 = 620.;
const CONVERSATION_WIDTH: f32 = 360.;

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

fn clamp_panel_width(width: f32, room: f32) -> f32 {
    let max = if panel_is_overlay(room) {
        (room - 140.).max(MIN_WIDTH)
    } else {
        room - CONVERSATION_WIDTH
    };
    let max = max.min(MAX_WIDTH).min(room.max(0.));
    width.clamp(MIN_WIDTH.min(max), max)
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
        if self.panel != panel {
            if self.panel == SidePanel::Terminal {
                self.detach_terminal();
            }
            self.panel = panel;
            self.graph = graph_panel::GraphPanel::default();
            self.panel_file_changed(cx);
        }
        self.reload_panel(cx);
    }

    pub(super) fn close_panel(&mut self, cx: &mut Context<Self>) {
        if self.panel != SidePanel::None {
            self.detach_terminal();
            self.panel = SidePanel::None;
            self.panel_drag = None;
            self.graph = graph_panel::GraphPanel::default();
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
        let (message, loading, error) = match &self.panel {
            SidePanel::None => return,
            SidePanel::Terminal => {
                self.sync_terminal(cx);
                cx.notify();
                return;
            }
            SidePanel::Graph { repo } => (
                ClientToHub::GitGraphGet {
                    machine,
                    session_id,
                    repo: repo.clone(),
                },
                &mut self.graph.loading,
                &mut self.graph.error,
            ),
            SidePanel::Folder { path } => (
                ClientToHub::DirGet {
                    machine,
                    session_id,
                    path: path.clone(),
                },
                &mut self.files.loading,
                &mut self.files.error,
            ),
            SidePanel::File { path } => (
                ClientToHub::FileGet {
                    machine,
                    session_id,
                    path: path.clone(),
                },
                &mut self.files.loading,
                &mut self.files.error,
            ),
        };
        if *loading {
            return;
        }
        let result = match &self.screen {
            Screen::Connected(live) if matches!(live.link, Link::Online) => {
                if live.panel_machine_connected() {
                    live.send(&message).map_err(|e| e.to_string())
                } else {
                    Err("対象マシンがオフラインです".into())
                }
            }
            _ => Err("Gasho サーバーにつながっていません".into()),
        };
        *loading = result.is_ok();
        *error = result.err();
        self.request_panel_images();
        cx.notify();
    }

    pub(super) fn panel_connection_lost(&mut self, cx: &mut Context<Self>) {
        self.terminal_disconnected();
        self.cancel_panel_loads("Gasho サーバーにつながっていません");
        self.panel_file_connection_lost(cx);
    }

    pub(super) fn cancel_panel_loads(&mut self, error: &str) {
        if std::mem::take(&mut self.graph.loading) {
            self.graph.error = Some(error.into());
        }
        if std::mem::take(&mut self.files.loading) {
            self.files.error = Some(error.into());
        }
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
                self.graph.loading = false;
                if let Some(graph) = graph {
                    self.graph.show(graph);
                    self.graph.error = None;
                } else {
                    self.graph.error = Some(error.unwrap_or_else(|| "Git グラフを読み込めませんでした".into()));
                }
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
                self.files.loading = false;
                if let Some(mut dir) = dir {
                    // Folders first, as gasho-web lists them; sorted here rather than each time the list is drawn.
                    dir.entries.sort_by_key(|entry| entry.kind != "dir");
                    self.files.dir = Some(dir);
                    self.files.error = None;
                } else {
                    self.files.error = Some(error.unwrap_or_else(|| "フォルダーを読み込めませんでした".into()));
                }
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
                self.panel_images_received(path, dir.entries);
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
                self.files.loading = false;
                if let Some(file) = file {
                    self.files.error = None;
                    self.panel_file_received(file, cx);
                } else {
                    self.files.edit_on_load = false;
                    self.files.error = Some(error.unwrap_or_else(|| "ファイルを読み込めませんでした".into()));
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// The panel in the conversation's place, while the window is narrow; closing it shows the conversation again.
    pub(super) fn alone_panel(&self, width: f32, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.panel_alone() {
            return None;
        }
        let body = self.panel_body(true, width, cx)?;
        Some(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .bg(rgb(BACKGROUND))
                .child(body)
                .into_any_element(),
        )
    }

    /// The files or the Git graph; `alone`, a link back to the conversation closes it, rather than its ×.
    fn panel_body(&self, alone: bool, width: f32, cx: &Context<Self>) -> Option<AnyElement> {
        let (machine, session_id) = self.panel_session()?;
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live.detail.as_ref()?;
        // Alone, the panel is drawn in `Root`; beside the conversation, in a view of its own.
        let layer = if alone {
            &self.parts.root_motion
        } else {
            &self.parts.dock_motion
        };
        let body = match &self.panel {
            SidePanel::None => return None,
            SidePanel::Terminal => AnyView::from(self.parts.terminal.clone()).into_any_element(),
            SidePanel::Graph { repo } => {
                if let Some((machine, session)) = live.machines.session(machine, session_id) {
                    graph_panel::render(
                        session,
                        machine.connected && matches!(live.link, Link::Online),
                        repo.as_deref(),
                        &self.graph,
                        width,
                        alone,
                        layer,
                        cx,
                    )
                    .into_any_element()
                } else {
                    div()
                        .p_3()
                        .text_color(rgb(MUTED_FG))
                        .child("セッションを読み込めませんでした")
                        .child(if alone {
                            back_to_session("back-from-unavailable-graph", cx).into_any_element()
                        } else {
                            div()
                                .id("close-unavailable-graph")
                                .cursor_pointer()
                                .child("閉じる ×")
                                .on_click(cx.listener(|this, _, _, cx| this.close_panel(cx)))
                                .into_any_element()
                        })
                        .into_any_element()
                }
            }
            SidePanel::Folder { .. } | SidePanel::File { .. } => files_panel::render(self, detail, alone, layer, cx),
        };
        Some(body)
    }

    /// How the panel beside the conversation is laid out in `room`, while one is open beside it: the window is wide.
    pub(super) fn dock_layout(&self, room: f32) -> Option<Dock> {
        (!self.sidebar.narrow && self.panel != SidePanel::None && self.panel_session().is_some()).then(|| Dock {
            width: clamp_panel_width(self.panel_width, room),
            overlay: panel_is_overlay(room),
        })
    }

    /// The panel beside the conversation, filling the place [`Self::dock_layout`] lays out for it in `room`.
    pub(super) fn docked_panel(&self, room: f32, cx: &Context<Self>) -> Option<AnyElement> {
        let Dock { width, overlay } = self.dock_layout(room)?;
        let body = self.panel_body(false, width, cx)?;
        Some(
            div()
                .debug_selector(|| "dock".into())
                .relative()
                .when(overlay, |b| b.shadow_lg().occlude())
                .flex()
                .flex_col()
                .size_full()
                .border_l_1()
                .border_color(border())
                .bg(rgb(BACKGROUND))
                .child(body)
                .child(
                    div()
                        .id("dock-resize")
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full()
                        .w(px(6.))
                        .cursor(CursorStyle::ResizeLeftRight)
                        .hover_now(|b| b.bg(rgba(0xffffff14)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                if event.click_count >= 2 {
                                    this.panel_width = DEFAULT_WIDTH;
                                    this.panel_drag = None;
                                } else {
                                    this.panel_drag = Some((f32::from(event.position.x), width));
                                }
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                )
                .into_any_element(),
        )
    }

    pub(super) fn resize_panel(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some((x, width)) = self.panel_drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.panel_drag = None;
            return;
        }
        let width = clamp_panel_width(width + x - f32::from(event.position.x), self.main_width(window));
        if width != self.panel_width {
            self.panel_width = width;
            cx.notify();
        }
    }
}

/// The link back to the conversation atop a panel that takes its place, as gasho-web's.
pub(super) fn back_to_session(id: &'static str, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .tw_text_xs()
        .text_color(rgb(MUTED_FG))
        .cursor_pointer()
        .hover_now(|b| b.text_color(rgb(FOREGROUND)))
        .child(icon("arrow-left", 14., rgb(MUTED_FG)))
        .child("セッションに戻る")
        .on_click(cx.listener(|this, _, _, cx| this.close_panel(cx)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_width_fits_the_room_in_both_layouts() {
        assert_eq!(clamp_panel_width(620., 600.), 460.);
        assert_eq!(clamp_panel_width(620., 800.), 440.);
        assert_eq!(clamp_panel_width(700., 1200.), 620.);
    }

    #[test]
    fn panel_minimum_yields_to_a_window_narrower_than_the_panel() {
        assert_eq!(clamp_panel_width(420., 300.), 300.);
        assert_eq!(clamp_panel_width(300., 800.), 380.);
    }
}
