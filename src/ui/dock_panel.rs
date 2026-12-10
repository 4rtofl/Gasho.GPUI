use gasho_gpui::{
    file_text::parent_path,
    state::{ClientToHub, HubToClient},
};
use gpui::{
    AnyElement, Context, CursorStyle, MouseButton, MouseDownEvent, MouseMoveEvent, Window, div, prelude::*, px, rgb,
    rgba,
};

use super::theme::{BACKGROUND, MUTED_FG, border};
use super::{Link, Root, Route, Screen, SidePanel, files_panel, graph_panel};

pub(super) const DEFAULT_WIDTH: f32 = 420.;
const MIN_WIDTH: f32 = 380.;
const MAX_WIDTH: f32 = 620.;
const CONVERSATION_WIDTH: f32 = 360.;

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
            self.panel = panel;
            self.graph = graph_panel::GraphPanel::default();
            self.panel_file_changed(cx);
        }
        self.reload_panel(cx);
    }

    pub(super) fn close_panel(&mut self, cx: &mut Context<Self>) {
        if self.panel != SidePanel::None {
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
                    self.graph.graph = Some(graph);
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
                if let Some(dir) = dir {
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

    pub(super) fn docked_panel(&self, room: f32, cx: &Context<Self>) -> Option<AnyElement> {
        let (machine, session_id) = self.panel_session()?;
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live.detail.as_ref()?;
        let overlay = panel_is_overlay(room);
        let width = clamp_panel_width(self.panel_width, room);
        let body = match &self.panel {
            SidePanel::None => return None,
            SidePanel::Graph { repo } => {
                if let Some((machine, session)) = live.machines.session(machine, session_id) {
                    graph_panel::render(
                        session,
                        machine.connected && matches!(live.link, Link::Online),
                        repo.as_deref(),
                        &self.graph,
                        width,
                        cx,
                    )
                    .into_any_element()
                } else {
                    div()
                        .p_3()
                        .text_color(rgb(MUTED_FG))
                        .child("セッションを読み込めませんでした")
                        .child(
                            div()
                                .id("close-unavailable-graph")
                                .cursor_pointer()
                                .child("閉じる ×")
                                .on_click(cx.listener(|this, _, _, cx| this.close_panel(cx))),
                        )
                        .into_any_element()
                }
            }
            SidePanel::Folder { .. } | SidePanel::File { .. } => files_panel::render(self, detail, cx),
        };
        Some(
            div()
                .relative()
                .when(overlay, |b| b.absolute().right_0().top_0().shadow_lg().occlude())
                .flex()
                .flex_col()
                .flex_none()
                .min_h_0()
                .h_full()
                .w(px(width))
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
                        .hover(|b| b.bg(rgba(0xffffff14)))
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
