//! The dialogs besides the launcher's and the menus a right click opens, as gasho-web has them: registering
//! repositories with each working server (`components/repos-dialog.tsx`), cloning one and registering it
//! (`components/clone-repo-dialog.tsx`), naming and removing worktrees
//! (`components/worktree-menu.tsx`), the menus of the sidebar's worktrees and the session tabs
//! (`components/session-menu.tsx`), and renaming a registered device and revoking its registration
//! (`views/devices.tsx`), which `devices` opens and answers.

use std::collections::{HashMap, HashSet};

use gasho_gpui::folders::{clone_path, clone_problem, daemon_at_least, folder_choices, repo_folder_name};
use gasho_gpui::outside;
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, SessionStatus, WorktreeChanges, display_name};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::{self, Renamed, basename, is_inside, remove_problem, rename_by_replacing, shown_status};
use gpui::{
    AnyElement, Context, Entity, FontWeight, MouseButton, Pixels, Point, SharedString, Window, anchored, deferred, div,
    prelude::*, px, rgb, rgba,
};

use super::devices::{self, DeviceDialog};
use super::icons::icon;
use super::input::TextInput;
use super::session_tabs::session_dot;
use super::theme::*;
use super::{
    CLONE_AS, CLONE_REPO, DEVICE_NAME, FOLDER, LaunchPlacement, Live, NAMES_REPLACE, NAMES_SEARCH, REPO_PATH, Root,
    Route, Screen, WORKTREE_NAME, failed, with_warning,
};

mod bulk_remove;
use bulk_remove::BulkRemove;

/// red-600, the ground of the button that removes.
const DANGER: u32 = 0xdc2626;

pub(super) fn session_actions_unavailable(machine: &MachineInfo) -> Option<String> {
    if !machine.connected {
        Some(format!("{} はオフラインです。", machine.name))
    } else if !daemon_at_least(machine.daemon_version.as_deref(), 0, 9) {
        Some(format!(
            "{} の gasho-daemon を 0.9.0 以上に更新すると使えます。",
            machine.name
        ))
    } else {
        None
    }
}

/// What the lost connection leaves untold.
const LOST: &str = "接続が切れたため、結果を確かめられませんでした。届いていない場合はもう一度送ってください";

pub enum Dialog {
    Repos(Repos),
    Clone(CloneRepo),
    WorktreeName(WorktreeName),
    WorktreeNames(WorktreeNames),
    WorktreeRemove(WorktreeRemove),
    BulkRemove(BulkRemove),
    EndOutside(EndOutside),
    DeviceRename(DeviceDialog),
    DeviceRevoke(DeviceDialog),
}

/// Registering repositories with each working server and taking them off.
#[derive(Default)]
pub struct Repos {
    /// The working server a folder typed in is registered with.
    pub target: String,
    busy: Option<RepoRequest>,
    pub error: Option<SharedString>,
    pub notice: Option<SharedString>,
}

struct RepoRequest {
    request_id: String,
    machine: String,
    path: String,
    action: RepoAction,
}

#[derive(Clone, Copy)]
enum RepoAction {
    Register { typed: bool },
    Unregister,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneStep {
    Clone,
    Register,
}

/// Cloning a repository onto a working server, then registering it.
pub struct CloneRepo {
    pub machine: String,
    /// The step that waits for its answer, with its `requestId`.
    pub running: Option<(CloneStep, String)>,
    /// Where the clone went, once it is known.
    pub cloned: Option<String>,
    pub error: Option<SharedString>,
    /// Cloned or perhaps cloned, but not known to be registered: what to say, the folder and why.
    pub unfinished: Option<(SharedString, String, SharedString)>,
}

pub struct WorktreeName {
    pub machine: String,
    pub path: String,
    /// The name it has now.
    pub current: Option<String>,
    /// Its branch, or its folder's name, which it shows without a name.
    pub label: String,
    pub machine_name: String,
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

/// Renaming the worktrees selected together by replacing a text in the name each shows (its branch when it has none).
/// Each one's name now and what it becomes show before anything is sent; only those that change are.
#[derive(Default)]
pub struct WorktreeNames {
    /// Their keys, in the order the sidebar showed them.
    pub keys: Vec<String>,
    /// The `worktree.name` sent and not answered yet: its `requestId` and the worktree's key.
    pub busy: Vec<(String, String)>,
    /// Why some were not renamed by the last press, by key.
    pub failed: HashMap<String, SharedString>,
    /// Those renamed by this replacing: a second press, for the others, does not replace in their new names again.
    pub renamed: HashSet<String>,
    /// Those renamed by the press whose answers are not all in: added to `renamed` once they are.
    answered: Vec<String>,
    pub error: Option<SharedString>,
}

/// A worktree of [`WorktreeNames`]: its name now and what it becomes.
pub struct PlannedName {
    pub key: String,
    pub machine: String,
    pub path: String,
    /// Its branch, or its folder's name, which it shows without a name.
    pub label: String,
    pub before: String,
    pub after: Renamed,
}

impl PlannedName {
    /// The name to send, `None` to take it away: `None` when nothing is sent.
    fn to_send(&self) -> Option<Option<String>> {
        match &self.after {
            Renamed::Named(name) => Some(Some(name.clone())),
            Renamed::Cleared => Some(None),
            Renamed::Unchanged | Renamed::Refused { .. } => None,
        }
    }
}

/// What `search` replaced with `replacement` makes of the names of the worktrees, as the working servers have them now:
/// once some were renamed and others failed, those renamed show as they are.
pub fn plan_names(live: &Live, d: &WorktreeNames, search: &str, replacement: &str) -> Vec<PlannedName> {
    let entries = worktree::worktrees(&live.machines.list);
    d.keys
        .iter()
        .filter_map(|key| entries.iter().find(|e| e.key == *key))
        .map(|e| PlannedName {
            key: e.key.clone(),
            machine: e.machine_id.clone(),
            path: e.path.clone(),
            label: e.label.clone(),
            before: e.title().to_owned(),
            after: if d.renamed.contains(&e.key) {
                Renamed::Unchanged
            } else {
                rename_by_replacing(e.name.as_deref(), &e.label, search, replacement)
            },
        })
        .collect()
}

pub struct WorktreeRemove {
    pub machine: String,
    pub machine_name: String,
    pub path: String,
    pub branch: Option<String>,
    /// The sessions it ends: their id, name and dot.
    pub sessions: Vec<(String, String, u32)>,
    pub delete_branch: bool,
    pub busy: Option<String>,
    pub error: Option<SharedString>,
    /// What kept it from being removed: the next removal is with `force`.
    pub changes: Option<WorktreeChanges>,
}

pub struct OutsideRow {
    pub session_id: String,
    pub pid: Option<u32>,
    pub name: String,
    pub dot: u32,
    pub time: Option<String>,
    pub working: bool,
}

/// Hub's per-request limit for `session.end` (`maxEndSessions` in Gasho.Hub).
const MAX_END_SESSIONS: usize = 100;

pub(super) fn take_end_batch(pending: &mut Vec<String>) -> Vec<String> {
    let take = pending.len().min(MAX_END_SESSIONS);
    pending.drain(..take).collect()
}

/// Confirmation dialog for ending Claude Code sessions started outside Gasho in one worktree.
pub struct EndOutside {
    pub machine: String,
    pub machine_name: String,
    pub worktree_path: String,
    pub worktree_key: String,
    pub sessions: Vec<OutsideRow>,
    pub busy: Option<String>,
    /// Remaining session IDs queued for follow-up `session.end` batches when there are more than `MAX_END_SESSIONS`.
    pub pending: Vec<String>,
    /// Session IDs already ended in earlier batches of the current confirmation run.
    pub ended_so_far: Vec<String>,
    /// Warnings collected across batches of the current confirmation run.
    pub warnings: Vec<String>,
    pub error: Option<SharedString>,
}

fn build_outside_rows(machine: &MachineInfo, worktree_path: &str, now: f64) -> Vec<OutsideRow> {
    outside::outside_sessions(machine, worktree_path)
        .into_iter()
        .map(|s| {
            let status = shown_status(s);
            let at = s.last_activity_at.or(s.started_at);
            OutsideRow {
                session_id: s.session_id.clone(),
                pid: s.pid,
                name: display_name(s),
                dot: session_dot(machine, s),
                time: at.map(|t| relative_time(t, now)),
                working: matches!(status, SessionStatus::Busy | SessionStatus::Waiting),
            }
        })
        .collect()
}

impl Dialog {
    pub(super) fn visible_fields(&self, live: &Live) -> &'static [usize] {
        match self {
            Self::Repos(d) if live.machines.list.iter().any(|m| m.id == d.target && m.connected) => &[REPO_PATH],
            Self::Clone(d) if d.unfinished.is_none() && d.selected_machine(live).is_some() => {
                &[CLONE_REPO, FOLDER, CLONE_AS]
            }
            Self::WorktreeName(_) => &[WORKTREE_NAME],
            Self::DeviceRename(_) => &[DEVICE_NAME],
            Self::WorktreeNames(_) => &[NAMES_SEARCH, NAMES_REPLACE],
            _ => &[],
        }
    }

    /// Whether something waits for its answer: the dialog stays open to show it.
    pub fn busy(&self) -> bool {
        match self {
            Self::Repos(d) => d.busy.is_some(),
            Self::Clone(d) => d.running.is_some(),
            Self::WorktreeName(d) => d.busy.is_some(),
            Self::WorktreeNames(d) => !d.busy.is_empty(),
            Self::WorktreeRemove(d) => d.busy.is_some(),
            Self::BulkRemove(d) => d.busy(),
            Self::EndOutside(d) => d.busy.is_some(),
            Self::DeviceRename(d) | Self::DeviceRevoke(d) => d.busy,
        }
    }

    pub fn connection_lost(&mut self) {
        match self {
            Self::Repos(d) => {
                if d.busy.take().is_some() {
                    d.error = Some(LOST.into());
                }
            }
            Self::Clone(d) => {
                if let Some((step, _)) = d.running.take() {
                    let (title, path) = match step {
                        CloneStep::Clone => ("clone できたか分かりません", String::new()),
                        CloneStep::Register => (
                            "clone できましたが、登録できたか分かりません",
                            d.cloned.clone().unwrap_or_default(),
                        ),
                    };
                    d.unfinished = Some((
                        title.into(),
                        path,
                        "途中で Gasho サーバーとの接続が切れました。working server では clone が続いていることがあります。絞り込みのメニューの「リポジトリを登録・解除…」から、このフォルダーを登録できます。".into(),
                    ));
                }
            }
            Self::WorktreeName(d) => {
                if d.busy.take().is_some() {
                    d.error = Some(LOST.into());
                }
            }
            Self::WorktreeNames(d) => {
                if !d.busy.is_empty() {
                    d.busy.clear();
                    d.renamed.extend(d.answered.drain(..));
                    d.error = Some(LOST.into());
                }
            }
            Self::WorktreeRemove(d) => {
                if d.busy.take().is_some() {
                    d.error = Some(LOST.into());
                }
            }
            Self::BulkRemove(d) => d.connection_lost(),
            Self::EndOutside(d) => {
                if d.busy.take().is_some() {
                    d.pending.clear();
                    d.error = Some(LOST.into());
                }
            }
            // Asked over HTTP, not over the lost connection: its answer still comes.
            Self::DeviceRename(_) | Self::DeviceRevoke(_) => {}
        }
    }
}

/// What a right click opened a menu on.
pub enum Menu {
    /// A worktree of the sidebar, by its key.
    Worktree(String),
    /// The worktrees of the sidebar selected together, by key, in the order they show.
    Worktrees(Vec<String>),
    /// A session's tab.
    Session { machine: String, session_id: String },
}

pub struct OpenMenu {
    pub menu: Menu,
    /// Where it was clicked, in the window.
    pub at: Point<Pixels>,
}

impl Menu {
    pub(super) fn target_exists(&self, live: &Live) -> bool {
        match self {
            Self::Worktree(key) => worktree::worktrees(&live.machines.list)
                .iter()
                .any(|entry| entry.key == *key),
            Self::Worktrees(keys) => {
                let entries = worktree::worktrees(&live.machines.list);
                keys.iter().all(|key| entries.iter().any(|entry| entry.key == *key))
            }
            Self::Session { machine, session_id } => live.machines.session(machine, session_id).is_some(),
        }
    }
}

/// A label over what it names.
pub fn field_label(label: impl Into<SharedString>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().text_xs().text_color(rgb(MUTED_FG)).child(label.into()))
}

/// A box in a color at 10%, for what is said of a result.
pub fn notice_box(color: u32) -> gpui::Div {
    div().px_3().py_2().rounded(px(RADIUS_LG)).bg(soft(color)).text_sm()
}

/// A dialog: the window dimmed under it, a press there or Esc closing it (unless something waits for its answer,
/// which [`Root::close_modal`] tells).
pub fn modal(id: &'static str, width: f32, panel: impl IntoElement, cx: &Context<Root>) -> AnyElement {
    deferred(
        div()
            .id(SharedString::from(format!("{id}-overlay")))
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(rgba(0x00000080))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_modal(cx)))
            .child(
                div()
                    .id(id)
                    .occlude()
                    .w(px(width))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_5()
                    .rounded(px(RADIUS_2XL))
                    .border_1()
                    .border_color(border())
                    .bg(rgb(SURFACE))
                    .shadow_2xl()
                    .text_color(rgb(FOREGROUND))
                    .text_sm()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(panel),
            ),
    )
    .with_priority(2)
    .into_any_element()
}

fn title(text: &'static str, description: impl Into<SharedString>, busy: bool, cx: &Context<Root>) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(text))
                .child(div().text_xs().text_color(rgb(MUTED_FG)).child(description.into())),
        )
        .child(
            div()
                .id("dialog-close")
                .flex_none()
                .p_1()
                .rounded(px(RADIUS_SM))
                .when(busy, |b| b.opacity(0.4))
                .when(!busy, |b| {
                    b.cursor_pointer()
                        .hover(|b| b.bg(rgb(SURFACE_HOVER)))
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))
                })
                .child(icon("x", 16., rgb(MUTED_FG))),
        )
}

pub(super) fn secondary(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    quiet_button(id, label, enabled)
        .h(px(36.))
        .px(px(14.))
        .rounded(px(RADIUS_LG))
        .bg(rgba(0))
        .border_1()
        .border_color(border())
        .when(enabled, |b| b.hover(|b| b.bg(rgb(SURFACE_RAISED))))
}

pub(super) fn primary(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    button(id, label, enabled).h(px(36.)).px(px(14.)).rounded(px(RADIUS_LG))
}

pub(super) fn danger(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(36.))
        .px(px(14.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .bg(rgb(DANGER))
        .text_color(rgb(0xffffff))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(0xef4444))))
}

pub(super) fn error_text(error: Option<SharedString>) -> Option<impl IntoElement> {
    error.map(|e| div().text_sm().text_color(rgb(DESTRUCTIVE)).child(e))
}

pub fn render(live: &Live, dialog: &Dialog, inputs: &[Entity<TextInput>], cx: &Context<Root>) -> AnyElement {
    match dialog {
        Dialog::Repos(d) => modal("repos", 576., render_repos(live, d, inputs, cx), cx),
        Dialog::Clone(d) => modal("clone", 512., render_clone(live, d, inputs, cx), cx),
        Dialog::WorktreeName(d) => modal("worktree-name", 448., render_worktree_name(d, inputs, cx), cx),
        Dialog::WorktreeNames(d) => modal("worktree-names", 512., render_worktree_names(live, d, inputs, cx), cx),
        Dialog::WorktreeRemove(d) => modal("worktree-remove", 448., render_worktree_remove(d, cx), cx),
        Dialog::BulkRemove(d) => modal("worktrees-remove", 512., bulk_remove::render(d, cx), cx),
        Dialog::EndOutside(d) => modal("end-outside", 448., render_end_outside(d, cx), cx),
        Dialog::DeviceRename(d) => modal("device-rename", 448., devices::render_rename(d, inputs, cx), cx),
        Dialog::DeviceRevoke(d) => modal("device-revoke", 448., devices::render_revoke(d, cx), cx),
    }
}

fn render_repos(live: &Live, d: &Repos, inputs: &[Entity<TextInput>], cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy.is_some();
    let machines = &live.machines.list;
    let typed = inputs[REPO_PATH].read(cx).text().trim().to_owned();
    let composing = inputs[REPO_PATH].read(cx).is_composing();
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(title(
            "リポジトリの登録",
            "登録したリポジトリの worktree は、Gasho の会話が無くてもサイドバーに出ます。working server ごとに登録します。",
            busy,
            cx,
        ))
        .when(machines.is_empty(), |b| {
            b.child(div().text_sm().text_color(rgb(MUTED_FG)).child("working server がありません。"))
        })
        .children(machines.iter().map(|m| {
            let target = m.id == d.target;
            let section = div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(m.name.clone())
                        .when(!m.connected, |b| {
                            b.child(div().text_xs().text_color(rgb(MUTED_FG)).child("オフライン"))
                        }),
                );
            let section = if m.repos.is_empty() {
                section.child(div().text_xs().text_color(rgb(MUTED_FG)).child("登録したリポジトリはありません。"))
            } else {
                section.child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .children(m.repos.iter().enumerate().map(|(i, r)| {
                            let (machine, path) = (m.id.clone(), r.path.clone());
                            let enabled = m.connected && !busy;
                            let name = r.github.as_ref().map_or_else(
                                || basename(&r.path).trim_end_matches(".git").to_owned(),
                                |g| g.name.clone(),
                            );
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .px_3()
                                .py_2()
                                .when(i > 0, |b| b.border_t_1().border_color(border()))
                                .child(icon("folder-git-2", 16., rgb(MUTED_FG)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            div().truncate().text_sm().child(name).child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(MUTED_FG))
                                                    .child(format!(" · worktree {}", r.worktrees.len())),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .truncate()
                                                .font_family(MONO)
                                                .text_xs()
                                                .text_color(rgb(MUTED_FG))
                                                .child(r.path.clone()),
                                        )
                                        .when_some(r.error.clone(), |b, e| {
                                            b.child(div().text_xs().text_color(rgb(DESTRUCTIVE)).child(e))
                                        }),
                                )
                                .child(
                                    secondary(
                                        SharedString::from(format!("unregister-{}-{}", m.id, r.path)),
                                        if d.busy.as_ref().is_some_and(|request| {
                                            matches!(request.action, RepoAction::Unregister)
                                                && request.machine == m.id
                                                && request.path == r.path
                                        }) {
                                            "解除しています…"
                                        } else {
                                            "解除"
                                        },
                                        enabled,
                                    )
                                    .h(px(32.))
                                    .px_3()
                                    .when(enabled, |b| {
                                        b.on_click(cx.listener(move |this, _, _, cx| this.unregister_repo(&machine, &path, cx)))
                                    }),
                                )
                        })),
                )
            };
            if !m.connected {
                return section;
            }
            let taken: Vec<&str> = m.repos.iter().map(|r| r.path.as_str()).collect();
            let offered: Vec<&gasho_gpui::state::FolderRepo> = m
                .folder_repos
                .iter()
                .flatten()
                .filter(|r| !taken.contains(&r.path.as_str()))
                .collect();
            let candidates = match &m.folder_repos {
                None => div()
                    .text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child("この working server の gasho-daemon は古いため、リポジトリの候補を出せません。gasho-daemon を更新すると候補が出ます。")
                    .into_any_element(),
                Some(_) if offered.is_empty() => div()
                    .text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child("Claude Code が信頼しているフォルダーのリポジトリは、すべて登録してあります。")
                    .into_any_element(),
                Some(_) => div()
                    .id(SharedString::from(format!("repo-candidates-{}", m.id)))
                    .flex()
                    .flex_col()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .max_h(px(208.))
                    .overflow_y_scroll()
                    .children(offered.into_iter().enumerate().map(|(i, r)| {
                        let (machine, path) = (m.id.clone(), r.path.clone());
                        div()
                            .id(SharedString::from(format!("offer-{}-{}", m.id, r.path)))
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .py_2()
                            .when(i > 0, |b| b.border_t_1().border_color(border()))
                            .when(!busy, |b| {
                                b.cursor_pointer()
                                    .hover(|b| b.bg(rgb(SURFACE_RAISED)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.register_repo(&machine, &path, false, cx)
                                    }))
                            })
                            .child(icon("plus", 14., rgb(MUTED_FG)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().truncate().text_sm().child(basename(&r.path).to_owned()))
                                    .child(
                                        div()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_xs()
                                            .text_color(rgb(MUTED_FG))
                                            .child(r.path.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(MUTED_FG))
                                    .child(format!("worktree {}", r.worktree_count)),
                            )
                    }))
                    .into_any_element(),
            };
            let id = m.id.clone();
            let ready = !busy && !typed.is_empty() && !composing;
            section
                .child(div().text_xs().text_color(rgb(MUTED_FG)).child("登録するリポジトリ"))
                .child(candidates)
                .child(if target {
                    field_label("一覧に無いフォルダーを登録する（worktree のフォルダーや、worktree を並べた親フォルダーなら、そのリポジトリを登録します）")
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(div().flex_1().min_w_0().child(inputs[REPO_PATH].clone()))
                                .child(
                                    primary("register-typed", "登録する", ready)
                                        .gap(px(6.))
                                        .flex_row_reverse()
                                        .child(icon("plus", 16., rgb(PRIMARY_FG)))
                                        .when(ready, |b| {
                                            b.on_click(cx.listener(|this, _, _, cx| this.register_typed(cx)))
                                        }),
                                ),
                        )
                        .into_any_element()
                } else {
                    div()
                        .id(SharedString::from(format!("repos-target-{}", m.id)))
                        .text_xs()
                        .text_color(rgb(MUTED_FG))
                        .cursor_pointer()
                        .hover(|b| b.text_color(rgb(FOREGROUND)))
                        .child("一覧に無いフォルダーを登録する…")
                        .on_click(cx.listener(move |this, _, window, cx| this.repos_target(&id, window, cx)))
                        .into_any_element()
                })
        }))
        .children(error_text(d.error.clone()))
        .when_some(d.notice.clone(), |b, notice| {
            b.child(div().text_sm().text_color(rgb(0x34d399)).child(notice))
        })
}

/// gasho-daemon 0.10.0 clones.
fn can_clone(m: &MachineInfo) -> bool {
    m.connected && daemon_at_least(m.daemon_version.as_deref(), 0, 10)
}

impl CloneRepo {
    fn selected_machine<'a>(&self, live: &'a Live) -> Option<&'a MachineInfo> {
        live.machines
            .list
            .iter()
            .find(|m| !self.machine.is_empty() && m.id == self.machine)
    }
}

fn render_clone(live: &Live, d: &CloneRepo, inputs: &[Entity<TextInput>], cx: &Context<Root>) -> impl IntoElement {
    let busy = d.running.is_some();
    let header = title(
        "リポジトリを clone",
        "working server の GitHub CLI で gh repo clone し、サイドバーの一覧に出るように登録します。",
        busy,
        cx,
    );
    let panel = div().flex().flex_col().gap_4().child(header);
    if let Some((what, path, reason)) = &d.unfinished {
        return panel
            .child(
                notice_box(AMBER)
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .text_color(rgb(0xfde68a))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::MEDIUM)
                            .child(icon("triangle-alert", 16., rgb(0xfde68a)))
                            .child(div().flex_1().min_w_0().child(what.clone())),
                    )
                    .when(!path.is_empty(), |b| {
                        b.child(div().font_family(MONO).text_xs().child(path.clone()))
                    })
                    .child(div().text_xs().child(reason.clone())),
            )
            .child(div().flex().justify_end().child(
                secondary("clone-close", "閉じる", true).on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
            ));
    }
    let candidates: Vec<&MachineInfo> = live.machines.list.iter().filter(|m| can_clone(m)).collect();
    let machine = d.selected_machine(live);
    let available = machine.is_some_and(can_clone);
    let panel = panel.when(candidates.len() > 1 || (!available && !candidates.is_empty()), |b| {
        b.child(
            field_label("working server").child(div().flex().flex_wrap().gap_2().children(
                candidates.iter().enumerate().map(|(i, m)| {
                    let on = m.id == d.machine;
                    let id = m.id.clone();
                    div()
                        .id(("clone-machine", i))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(if on { border_hover() } else { border() })
                        .when(on, |b| b.bg(rgb(SURFACE_RAISED)))
                        .when(!busy, |b| {
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.clone_machine(&id, cx)))
                        })
                        .child(dot(EMERALD))
                        .child(m.name.clone())
                }),
            )),
        )
    });
    let Some(machine) = machine else {
        return panel.child(div().text_sm().text_color(rgb(MUTED_FG)).child(if candidates.is_empty() {
            "clone できる working server がありません。接続していて、gasho-daemon が 0.10.0 以上の working server が必要です。"
        } else {
            "clone する working server を選んでください。"
        }));
    };
    let parent = inputs[FOLDER].read(cx).text().trim().to_owned();
    let repo = inputs[CLONE_REPO].read(cx).text().trim().to_owned();
    let name = inputs[CLONE_AS].read(cx).text().trim().to_owned();
    let composing = [FOLDER, CLONE_REPO, CLONE_AS]
        .iter()
        .any(|&i| inputs[i].read(cx).is_composing());
    let folders = folder_choices(&machine.folders, &[], true);
    let target = clone_path(&parent, &repo, &name);
    let ready = !busy && available && !repo.is_empty() && !parent.is_empty() && !composing;
    panel
        .when(!available && !busy, |b| {
            b.child(div().text_xs().text_color(rgb(DESTRUCTIVE)).child(format!(
                "{} では、いま clone できません（オフラインか、gasho-daemon が古いため）。つながるのを待つか、ほかの working server を選んでください。",
                machine.name
            )))
        })
        .child(field_label("clone するリポジトリ").child(inputs[CLONE_REPO].clone()))
        .child(
            field_label("clone 先のフォルダー")
                .child(inputs[FOLDER].clone())
                .child(div().flex().flex_wrap().gap_2().children(folders.iter().enumerate().map(|(i, f)| {
                    let on = *f == parent;
                    let picked = f.clone();
                    div()
                        .id(("clone-folder", i))
                        .px_2()
                        .py_1()
                        .rounded(px(RADIUS_MD))
                        .border_1()
                        .border_color(if on { border_hover() } else { border() })
                        .bg(rgb(if on { SURFACE_RAISED } else { BACKGROUND }))
                        .font_family(MONO)
                        .text_xs()
                        .text_color(rgb(if on { FOREGROUND } else { MUTED_FG }))
                        .when(!busy, |b| {
                            b.cursor_pointer()
                                .hover(|b| b.text_color(rgb(FOREGROUND)))
                                .on_click(cx.listener(move |this, _, _, cx| this.pick_folder(&picked, cx)))
                        })
                        .child(clip(f, 80))
                }))),
        )
        .child(field_label(format!(
            "フォルダーの名前（任意。空なら {}）",
            repo_folder_name(&repo).unwrap_or_else(|| "リポジトリの名前".into())
        ))
        .child(inputs[CLONE_AS].clone()))
        .when_some(target, |b, target| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px_3()
                    .py_2()
                    .rounded(px(RADIUS_LG))
                    .bg(rgba(0x0a0a0a66))
                    .child(div().text_xs().text_color(rgb(MUTED_FG)).child("clone される場所"))
                    .child(div().font_family(MONO).text_xs().child(target)),
            )
        })
        .when_some(d.running.as_ref().map(|(s, _)| *s), |b, step| {
            b.child(div().text_xs().text_color(rgb(MUTED_FG)).child(match step {
                CloneStep::Clone => {
                    "clone しています。大きいリポジトリでは最長 10 分かかります。終わるまで、このダイアログは閉じられません。"
                }
                CloneStep::Register => "clone できました。リポジトリを登録しています。",
            }))
        })
        .children(error_text(d.error.clone()))
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    secondary("clone-cancel", "やめる", !busy)
                        .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))),
                )
                .child(
                    primary(
                        "clone-run",
                        match d.running.as_ref().map(|(s, _)| *s) {
                            Some(CloneStep::Register) => "登録しています…",
                            Some(CloneStep::Clone) => "clone しています…",
                            None => "clone する",
                        },
                        ready,
                    )
                    .when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.clone_repo(cx)))),
                ),
        )
}

fn render_worktree_name(d: &WorktreeName, inputs: &[Entity<TextInput>], cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy.is_some();
    let typed = inputs[WORKTREE_NAME].read(cx).text().trim().to_owned();
    let unchanged = typed == d.current.clone().unwrap_or_default();
    let ready = !busy && !unchanged && !inputs[WORKTREE_NAME].read(cx).is_composing();
    div()
        .flex()
        .flex_col()
        .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("名前を変更"))
        .child(div().mt_2().text_sm().text_color(rgb(MUTED_FG)).child(
            "サイドバーで、ブランチ名の代わりにこの名前を出します。どの端末にも同じ名前が出ます。名前を消すと、ブランチ名に戻ります。",
        ))
        .child(
            div()
                .mt_3()
                .truncate()
                .font_family(MONO)
                .text_xs()
                .text_color(rgb(MUTED_FG))
                .child(format!("{} · {}", d.label, d.machine_name)),
        )
        .child(div().mt_4().child(field_label("名前").child(inputs[WORKTREE_NAME].clone())))
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .when(d.current.is_some(), |b| {
                    b.child(
                        secondary("worktree-name-clear", "名前を消す", !busy)
                            .mr_auto()
                            .when(!busy, |b| {
                                b.on_click(cx.listener(|this, _, _, cx| this.save_worktree_name(true, cx)))
                            }),
                    )
                })
                .child(
                    secondary("worktree-name-cancel", "キャンセル", !busy)
                        .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))),
                )
                .child(
                    primary("worktree-name-save", if busy { "変更しています…" } else { "変更する" }, ready)
                        .when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.save_worktree_name(false, cx)))),
                ),
        )
}

fn render_worktree_names(
    live: &Live,
    d: &WorktreeNames,
    inputs: &[Entity<TextInput>],
    cx: &Context<Root>,
) -> impl IntoElement {
    let busy = !d.busy.is_empty();
    let (search, replacement) = (inputs[NAMES_SEARCH].read(cx), inputs[NAMES_REPLACE].read(cx));
    let composing = search.is_composing() || replacement.is_composing();
    let plan = plan_names(live, d, search.text(), replacement.text());
    let changes = plan.iter().filter(|p| p.to_send().is_some()).count();
    let ready = !busy && !composing && changes > 0;
    let muted = |text: String| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(rgb(MUTED_FG))
            .child(text)
    };
    let rows = plan.into_iter().map(|p| {
        let error = d.failed.get(&p.key).cloned().or(match &p.after {
            Renamed::Refused { error, .. } => Some(error.clone().into()),
            _ => None,
        });
        let after = match p.after {
            Renamed::Named(name) => div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(name),
            Renamed::Cleared => muted(format!("{}（名前を消す）", p.label)),
            Renamed::Refused { after, .. } => div().flex_1().min_w_0().truncate().child(after),
            Renamed::Unchanged => muted("変わりません".to_owned()),
        };
        div()
            .px_2()
            .py(px(6.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().truncate().child(p.before))
                    .child(icon("arrow-right", 14., rgb(MUTED_FG)))
                    .child(after),
            )
            .children(error.map(|e| div().text_xs().text_color(rgb(DESTRUCTIVE)).child(e)))
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!("{} 件の worktree の名前を変更", d.keys.len())),
        )
        .child(
            div()
                .mt_2()
                .text_sm()
                .text_color(rgb(MUTED_FG))
                .child("今の名前（名前が無ければブランチ名）の中の検索文字列を、すべて置換文字列に置き換えます。"),
        )
        .child(
            div()
                .mt_4()
                .flex()
                .gap_3()
                .child(
                    field_label("検索文字列")
                        .flex_1()
                        .min_w_0()
                        .child(inputs[NAMES_SEARCH].clone()),
                )
                .child(
                    field_label("置換文字列")
                        .flex_1()
                        .min_w_0()
                        .child(inputs[NAMES_REPLACE].clone()),
                ),
        )
        .child(
            div()
                .id("worktree-names-plan")
                .mt_3()
                .max_h(px(256.))
                .overflow_y_scroll()
                .p_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(rows),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    secondary("worktree-names-cancel", "キャンセル", !busy).when(!busy, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))
                    }),
                )
                .child(
                    primary(
                        "worktree-names-save",
                        if busy {
                            "変更しています…".to_owned()
                        } else if changes > 0 {
                            format!("{changes} 件を変更する")
                        } else {
                            "変更する".to_owned()
                        },
                        ready,
                    )
                    .when(ready, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.rename_worktrees(cx)))
                    }),
                ),
        )
}

fn changes_text(c: &WorktreeChanges) -> String {
    [
        (c.uncommitted > 0).then(|| format!("未コミットの変更 {} 件", c.uncommitted)),
        (c.unpushed > 0).then(|| format!("push していない commit {} 件", c.unpushed)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("、")
}

fn render_worktree_remove(d: &WorktreeRemove, cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy.is_some();
    let n = d.sessions.len();
    let fact = |label: &'static str, value: String, mono: bool| {
        div()
            .flex()
            .gap_3()
            .text_xs()
            .child(div().w(px(96.)).flex_none().text_color(rgb(MUTED_FG)).child(label))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(mono, |b| b.font_family(MONO))
                    .child(value),
            )
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("worktree を削除しますか？"),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .text_sm()
                .text_color(rgb(MUTED_FG))
                .child(if n > 0 {
                    format!("中の {n} 件のセッションの Claude Code を終了し、worktree のフォルダーを削除します（git worktree remove）。")
                } else {
                    "worktree のフォルダーを削除します（git worktree remove）。".to_owned()
                })
                .when(n > 0, |b| b.child(format!("会話の記録は {} に残ります。", d.machine_name))),
        )
        .child(
            div()
                .mt_3()
                .flex()
                .flex_col()
                .gap_1()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .child(fact("フォルダー", d.path.clone(), true))
                .child(fact("ブランチ", d.branch.clone().unwrap_or_else(|| "（なし）".into()), true))
                .child(fact("working server", d.machine_name.clone(), false)),
        )
        .when(n > 0, |b| {
            b.child(
                div()
                    .mt_3()
                    .flex()
                    .flex_col()
                    .p_1()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(border())
                    .children(d.sessions.iter().map(|(_, name, color)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .py(px(6.))
                            .child(dot(*color))
                            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    })),
            )
        })
        .when_some(d.branch.clone(), |b, branch| {
            b.child(
                div()
                    .id("delete-branch")
                    .mt_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(!busy, |b| {
                        b.cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_delete_branch(cx)))
                    })
                    .child(
                        div()
                            .flex_none()
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .border_1()
                            .border_color(border_hover())
                            .when(d.delete_branch, |b| {
                                b.bg(rgb(FOREGROUND)).child(icon("check", 12., rgb(BACKGROUND)))
                            }),
                    )
                    .child(div().flex_1().min_w_0().child(format!("ローカルのブランチ {branch} も消す"))),
            )
        })
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    secondary("worktree-remove-cancel", "キャンセル", !busy)
                        .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))),
                )
                .child(
                    danger(
                        "worktree-remove-run",
                        if busy {
                            "削除しています…"
                        } else if d.changes.is_some() {
                            "変更を捨てて削除"
                        } else {
                            "削除する"
                        },
                        !busy,
                    )
                    .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.remove_worktree(cx)))),
                ),
        )
}

fn render_end_outside(d: &EndOutside, cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy.is_some();
    let working = d.sessions.iter().any(|s| s.working);
    let can_end = !busy && !d.sessions.is_empty();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("この worktree の会話を Gasho に移しますか？"),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .text_sm()
                .text_color(rgb(MUTED_FG))
                .child(if working {
                    "Gasho の外（Orca や端末）で開いている次の会話の Claude Code を終了します。作業中の会話は、作業が途中で止まります。"
                } else {
                    "Gasho の外（Orca や端末）で開いている次の会話の Claude Code を終了します。"
                })
                .child(format!(
                    "会話の記録は {} に残ります。タブの左の過去の会話から、続けたい会話を Gasho で開き直せます。",
                    d.machine_name
                )),
        )
        .child(
            div()
                .id("end-outside-list")
                .mt_3()
                .max_h(px(240.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .p_1()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(d.sessions.iter().map(|s| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(6.))
                        .child(dot(s.dot))
                        .child(div().flex_1().min_w_0().truncate().child(s.name.clone()))
                        .when_some(s.time.clone(), |b, t| {
                            b.child(
                                div()
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .text_xs()
                                    .text_color(rgb(MUTED_FG))
                                    .child(t),
                            )
                        })
                })),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    secondary("end-outside-cancel", "キャンセル", !busy)
                        .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))),
                )
                .child(
                    danger(
                        "end-outside-run",
                        if busy { "終了しています…" } else { "終了する" },
                        can_end,
                    )
                    .when(can_end, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.confirm_end_outside(cx)))
                    }),
                ),
        )
}

fn menu_item(
    id: &'static str,
    name: &'static str,
    label: &'static str,
    enabled: bool,
    destructive: bool,
) -> gpui::Stateful<gpui::Div> {
    let color = if destructive { 0xf87171 } else { FOREGROUND };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .text_color(rgb(color))
        .when(!enabled, |b| b.opacity(0.4))
        .when(enabled, |b| {
            b.cursor_pointer().hover(move |b| {
                b.bg(if destructive {
                    soft(0xef4444)
                } else {
                    rgb(SURFACE_RAISED)
                })
            })
        })
        .child(icon(name, 16., rgb(if destructive { color } else { MUTED_FG })))
        .child(label)
}

pub fn render_menu(live: &Live, open: &OpenMenu, cx: &Context<Root>) -> AnyElement {
    let header = |text: String| {
        div()
            .px(px(10.))
            .pt_1()
            .pb(px(6.))
            .truncate()
            .text_xs()
            .text_color(rgb(MUTED_FG))
            .child(text)
    };
    let separator = || div().mx_1().my_1().h(px(1.)).bg(border());
    let content = match &open.menu {
        Menu::Worktree(key) => {
            let entries = worktree::worktrees(&live.machines.list);
            let Some(entry) = entries.iter().find(|e| e.key == *key) else {
                return div().into_any_element();
            };
            let machine = live.machines.list.iter().find(|m| m.id == entry.machine_id);
            let problem = machine.map_or_else(
                || Some("working server が一覧から外れました。".to_owned()),
                |m| remove_problem(m, entry),
            );
            let (rename_key, remove_key) = (key.clone(), key.clone());
            div()
                .child(header(entry.title().to_owned()))
                .child(
                    menu_item("menu-worktree-rename", "pencil", "名前を変更…", true, false).on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.menu = None;
                            this.open_worktree_name(&rename_key, window, cx);
                        },
                    )),
                )
                .child(separator())
                .child(
                    menu_item("menu-worktree-remove", "trash-2", "削除…", problem.is_none(), true).when(
                        problem.is_none(),
                        |b| {
                            b.on_click(cx.listener(move |this, _, _, cx| {
                                this.menu = None;
                                this.open_worktree_remove(&remove_key, cx);
                            }))
                        },
                    ),
                )
                .when_some(problem, |b, problem| {
                    b.child(
                        div()
                            .max_w(px(240.))
                            .px(px(10.))
                            .pt(px(6.))
                            .pb_1()
                            .text_xs()
                            .text_color(rgb(MUTED_FG))
                            .child(problem),
                    )
                })
        }
        Menu::Worktrees(keys) => {
            let can_remove = BulkRemove::can_remove(&live.machines.list, keys);
            let (rename_keys, remove_keys) = (keys.clone(), keys.clone());
            div()
                .child(header(format!("選んだ {} 件の worktree", keys.len())))
                .child(
                    menu_item("menu-worktrees-rename", "pencil", "名前を変更…", true, false).on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.menu = None;
                            if this.open_worktree_names(rename_keys.clone(), cx) {
                                window.focus(&this.focus(NAMES_SEARCH, cx));
                            }
                        },
                    )),
                )
                .child(separator())
                .child(
                    menu_item("menu-worktrees-remove", "trash-2", "削除…", can_remove, true).when(can_remove, |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.menu = None;
                            this.open_bulk_remove(&remove_keys, cx);
                        }))
                    }),
                )
                .when(!can_remove, |b| {
                    b.child(
                        div()
                            .max_w(px(240.))
                            .px(px(10.))
                            .pt(px(6.))
                            .pb_1()
                            .text_xs()
                            .text_color(rgb(MUTED_FG))
                            .child("選んだ worktree は、どれも削除できません。"),
                    )
                })
        }
        Menu::Session { machine, session_id } => {
            let Some((m, s)) = live.machines.session(machine, session_id) else {
                return div().into_any_element();
            };
            let unavailable = session_actions_unavailable(m);
            let ok = unavailable.is_none() && s.managed;
            let target = |action: SessionAction| {
                let (machine, session_id) = (machine.clone(), session_id.clone());
                cx.listener(
                    move |this: &mut Root, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Root>| {
                        this.menu = None;
                        this.session_action(&machine, &session_id, action, window, cx);
                    },
                )
            };
            div()
                .child(header(gasho_gpui::dashboard::session_label(s)))
                .child(
                    menu_item("menu-session-rename", "pencil", "名前を変更…", ok, false)
                        .when(ok, |b| b.on_click(target(SessionAction::Rename))),
                )
                .children(m.can_do(s.agent(), "fork").then(|| {
                    menu_item("menu-session-fork", "git-fork", "フォーク…", ok && m.can_launch, false)
                        .when(ok && m.can_launch, |b| b.on_click(target(SessionAction::Fork)))
                }))
                .child(separator())
                .child(
                    menu_item("menu-session-remove", "trash-2", "削除…", ok, true)
                        .when(ok, |b| b.on_click(target(SessionAction::Remove))),
                )
                .when_some(unavailable, |b, text| {
                    b.child(
                        div()
                            .max_w(px(240.))
                            .px(px(10.))
                            .pt(px(6.))
                            .pb_1()
                            .text_xs()
                            .text_color(rgb(MUTED_FG))
                            .child(text),
                    )
                })
        }
    };
    deferred(
        anchored().position(open.at).snap_to_window_with_margin(px(8.)).child(
            div()
                .id("context-menu")
                .occlude()
                .min_w(px(208.))
                .max_w(px(288.))
                .p(px(6.))
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(rgb(SURFACE))
                .shadow_xl()
                .text_sm()
                .text_color(rgb(FOREGROUND))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_menu(cx)))
                .child(content),
        ),
    )
    .with_priority(3)
    .into_any_element()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Rename,
    Fork,
    Remove,
}

/// Opening, closing and answering the dialogs and the menus.
impl Root {
    fn live_mut(&mut self) -> Option<&mut Live> {
        match &mut self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        }
    }

    /// Whether a dialog is open over the screen.
    pub(super) fn modal_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live)
            if live.dialog.is_some() || live.launcher_at(LaunchPlacement::Modal).is_some())
    }

    pub(super) fn clone_dialog_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if matches!(live.dialog, Some(Dialog::Clone(_))))
    }

    /// Closes the dialog open, unless something waits for its answer.
    pub(super) fn close_modal(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        match &live.dialog {
            Some(dialog) if !dialog.busy() => live.dialog = None,
            Some(_) => {}
            None if live.launcher_at(LaunchPlacement::Modal).is_some() => self.close_launcher(cx),
            None => {}
        }
        cx.notify();
    }

    pub(super) fn open_dialog(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        if self.home_launch_busy() {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.launcher = None;
        live.dialog = Some(dialog);
        if let Some(detail) = &mut live.detail {
            detail.viewer = None;
            detail.attached = None;
        }
        self.menu = None;
        self.palette = None;
        self.sidebar.filter_open = false;
        cx.notify();
    }

    pub(super) fn open_menu(&mut self, menu: Menu, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.sidebar.filter_open = false;
        self.menu = Some(OpenMenu { menu, at });
        cx.notify();
    }

    /// A worktree's row's menu: the menu of the rows selected together when it is one of them, as in Web.
    pub(super) fn open_worktree_menu(&mut self, key: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let selection = self.selected_worktrees(live);
        let menu = if selection.len() > 1 && selection.iter().any(|k| k == key) {
            Menu::Worktrees(selection)
        } else {
            Menu::Worktree(key.to_owned())
        };
        self.open_menu(menu, at, cx);
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    /// Sends a command built from a new `requestId`: the `requestId`, or why it could not be sent.
    fn send_command(&mut self, build: impl FnOnce(String) -> ClientToHub) -> Result<String, SharedString> {
        let request_id = self.request_id();
        let live = self
            .live_mut()
            .ok_or_else(|| SharedString::from("gasho-hub に接続していません"))?;
        live.send(&build(request_id.clone()))
            .map(|()| request_id)
            .map_err(|e| e.to_string().into())
    }

    pub(super) fn open_repos(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy()) else {
            return;
        };
        let target = live
            .machines
            .list
            .iter()
            .find(|m| m.connected)
            .or(live.machines.list.first())
            .map(|m| m.id.clone())
            .unwrap_or_default();
        self.set_value(REPO_PATH, "", cx);
        self.open_dialog(
            Dialog::Repos(Repos {
                target,
                ..Repos::default()
            }),
            cx,
        );
        if self.visible_fields(cx).contains(&REPO_PATH) {
            window.focus(&self.focus(REPO_PATH, cx));
        }
    }

    fn repos_target(&mut self, machine: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Dialog::Repos(d)) = self.live_mut().and_then(|l| l.dialog.as_mut())
            && d.busy.is_none()
        {
            d.target = machine.to_owned();
            if self.visible_fields(cx).contains(&REPO_PATH) {
                window.focus(&self.focus(REPO_PATH, cx));
            }
        }
        cx.notify();
    }

    fn repos_send(&mut self, machine: &str, path: &str, action: RepoAction, cx: &mut Context<Self>) {
        if !matches!(self.live_mut().and_then(|l| l.dialog.as_ref()), Some(Dialog::Repos(d)) if d.busy.is_none()) {
            return;
        }
        let sent = self.send_command(|request_id| {
            let machine = machine.to_owned();
            let path = path.to_owned();
            match action {
                RepoAction::Register { .. } => ClientToHub::RepoRegister {
                    request_id,
                    machine,
                    path,
                },
                RepoAction::Unregister => ClientToHub::RepoUnregister {
                    request_id,
                    machine,
                    path,
                },
            }
        });
        if let Some(Dialog::Repos(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            d.notice = None;
            match sent {
                Ok(request_id) => {
                    d.busy = Some(RepoRequest {
                        request_id,
                        machine: machine.to_owned(),
                        path: path.to_owned(),
                        action,
                    });
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    fn register_repo(&mut self, machine: &str, path: &str, typed: bool, cx: &mut Context<Self>) {
        if !path.starts_with('/') {
            if let Some(Dialog::Repos(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
                d.error = Some("フォルダーを絶対パスで入れてください。".into());
            }
            cx.notify();
            return;
        }
        self.repos_send(machine, path, RepoAction::Register { typed }, cx);
    }

    pub(super) fn register_typed(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[REPO_PATH], cx) {
            return;
        }
        let path = self.value(REPO_PATH, cx);
        let Some(Dialog::Repos(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        let target = d.target.clone();
        if !path.is_empty() {
            self.register_repo(&target, &path, true, cx);
        }
    }

    fn unregister_repo(&mut self, machine: &str, path: &str, cx: &mut Context<Self>) {
        self.repos_send(machine, path, RepoAction::Unregister, cx);
    }

    pub(super) fn open_clone(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy()) else {
            return;
        };
        let machine = live.machines.list.iter().find(|m| can_clone(m));
        let folder = machine
            .and_then(|m| folder_choices(&m.folders, &[], true).into_iter().next())
            .unwrap_or_default();
        let machine = machine.map(|m| m.id.clone()).unwrap_or_default();
        for field in [CLONE_REPO, CLONE_AS] {
            self.set_value(field, "", cx);
        }
        self.set_value(FOLDER, &folder, cx);
        self.open_dialog(
            Dialog::Clone(CloneRepo {
                machine,
                running: None,
                cloned: None,
                error: None,
                unfinished: None,
            }),
            cx,
        );
        if self.visible_fields(cx).contains(&CLONE_REPO) {
            window.focus(&self.focus(CLONE_REPO, cx));
        }
    }

    fn clone_machine(&mut self, machine: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let folder = live
            .machines
            .list
            .iter()
            .find(|m| m.id == machine)
            .and_then(|m| folder_choices(&m.folders, &[], true).into_iter().next())
            .unwrap_or_default();
        if let Some(Dialog::Clone(d)) = &mut live.dialog
            && d.running.is_none()
        {
            d.machine = machine.to_owned();
            d.error = None;
            self.set_value(FOLDER, &folder, cx);
        }
        cx.notify();
    }

    pub(super) fn clone_repo(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[FOLDER, CLONE_REPO, CLONE_AS], cx) {
            return;
        }
        let [parent, repo, name] = [FOLDER, CLONE_REPO, CLONE_AS].map(|i| self.value(i, cx));
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(Dialog::Clone(d)) = &live.dialog else {
            return;
        };
        let available = live.machines.list.iter().any(|m| m.id == d.machine && can_clone(m));
        if d.running.is_some() || !available {
            return;
        }
        let machine = d.machine.clone();
        if let Some(problem) = clone_problem(&parent, &repo, &name) {
            if let Some(Dialog::Clone(d)) = &mut live.dialog {
                d.error = Some(problem.into());
            }
            cx.notify();
            return;
        }
        let sent = self.send_command(|request_id| ClientToHub::RepoClone {
            request_id,
            machine,
            parent,
            repo,
            name: Some(name).filter(|n| !n.is_empty()),
        });
        if let Some(Dialog::Clone(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.running = Some((CloneStep::Clone, request_id));
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    pub(super) fn open_worktree_name(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy()) else {
            return;
        };
        let entries = worktree::worktrees(&live.machines.list);
        let Some(entry) = entries.into_iter().find(|e| e.key == key) else {
            return;
        };
        self.set_value(WORKTREE_NAME, entry.name.as_deref().unwrap_or(""), cx);
        self.open_dialog(
            Dialog::WorktreeName(WorktreeName {
                machine: entry.machine_id,
                path: entry.path,
                current: entry.name,
                label: entry.label,
                machine_name: entry.machine_name,
                busy: None,
                error: None,
            }),
            cx,
        );
        window.focus(&self.focus(WORKTREE_NAME, cx));
    }

    /// Names the worktree as written, or with `clear`, takes its name away.
    pub(super) fn save_worktree_name(&mut self, clear: bool, cx: &mut Context<Self>) {
        if self.composing(&[WORKTREE_NAME], cx) {
            return;
        }
        let name = if clear {
            String::new()
        } else {
            self.value(WORKTREE_NAME, cx)
        };
        let Some(Dialog::WorktreeName(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        if d.busy.is_some() || (!clear && name == d.current.clone().unwrap_or_default()) {
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let sent = self.send_command(|request_id| ClientToHub::WorktreeName {
            request_id,
            machine,
            path,
            name: Some(name).filter(|n| !n.is_empty()),
        });
        if let Some(Dialog::WorktreeName(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// Opens the renaming of the worktrees `keys` together, with nothing to replace yet: whether it opened.
    pub(super) fn open_worktree_names(&mut self, keys: Vec<String>, cx: &mut Context<Self>) -> bool {
        if self.live_mut().filter(|live| !live.modal_busy()).is_none() {
            return false;
        }
        self.set_value(NAMES_SEARCH, "", cx);
        self.set_value(NAMES_REPLACE, "", cx);
        self.open_dialog(
            Dialog::WorktreeNames(WorktreeNames {
                keys,
                ..WorktreeNames::default()
            }),
            cx,
        );
        true
    }

    /// The text to replace or what replaces it was edited: what failed is for the replacing before.
    pub(super) fn names_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::WorktreeNames(d)) = self.live_mut().and_then(|l| l.dialog.as_mut())
            && d.busy.is_empty()
        {
            d.failed.clear();
            d.renamed.clear();
            d.error = None;
            cx.notify();
        }
    }

    /// Sends the new names of those of the worktrees selected together whose names the replacing changes, each as one
    /// is renamed (`worktree.name`).
    pub(super) fn rename_worktrees(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[NAMES_SEARCH, NAMES_REPLACE], cx) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(Dialog::WorktreeNames(d)) = &live.dialog else {
            return;
        };
        if !d.busy.is_empty() {
            return;
        }
        let (search, replacement) = (
            self.inputs[NAMES_SEARCH].read(cx).text(),
            self.inputs[NAMES_REPLACE].read(cx).text(),
        );
        let changes: Vec<(String, String, String, Option<String>)> = plan_names(live, d, search, replacement)
            .into_iter()
            .filter_map(|p| {
                let name = p.to_send()?;
                Some((p.key, p.machine, p.path, name))
            })
            .collect();
        if changes.is_empty() {
            return;
        }
        let mut busy = Vec::new();
        let mut not_sent = HashMap::new();
        for (key, machine, path, name) in changes {
            match self.send_command(|request_id| ClientToHub::WorktreeName {
                request_id,
                machine,
                path,
                name,
            }) {
                Ok(request_id) => busy.push((request_id, key)),
                Err(e) => {
                    not_sent.insert(key, e);
                }
            }
        }
        if let Some(Dialog::WorktreeNames(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            d.busy = busy;
            d.failed = not_sent;
            d.answered.clear();
            d.error = None;
        }
        cx.notify();
    }

    pub(super) fn open_worktree_remove(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy()) else {
            return;
        };
        let entries = worktree::worktrees(&live.machines.list);
        let Some(entry) = entries.into_iter().find(|e| e.key == key) else {
            return;
        };
        let Some(machine) = live.machines.list.iter().find(|m| m.id == entry.machine_id) else {
            return;
        };
        if remove_problem(machine, &entry).is_some() {
            return;
        }
        let sessions = machine
            .sessions
            .iter()
            .filter(|s| is_inside(&s.cwd, &entry.path))
            .map(|s| {
                (
                    s.session_id.clone(),
                    gasho_gpui::dashboard::session_label(s),
                    session_dot(machine, s),
                )
            })
            .collect();
        self.open_dialog(
            Dialog::WorktreeRemove(WorktreeRemove {
                machine: entry.machine_id,
                machine_name: entry.machine_name,
                path: entry.path,
                branch: entry.branch,
                sessions,
                delete_branch: true,
                busy: None,
                error: None,
                changes: None,
            }),
            cx,
        );
    }

    fn toggle_delete_branch(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::WorktreeRemove(d)) = self.live_mut().and_then(|l| l.dialog.as_mut())
            && d.busy.is_none()
        {
            d.delete_branch = !d.delete_branch;
        }
        cx.notify();
    }

    fn send_worktree_remove(
        &mut self,
        machine: String,
        path: String,
        branch: Option<String>,
        force: bool,
    ) -> Result<String, SharedString> {
        self.send_command(|request_id| ClientToHub::WorktreeRemove {
            request_id,
            machine,
            path,
            branch,
            force: force.then_some(true),
            pushed: None,
        })
    }

    /// Removes the worktree; once it was kept for its changes, with `force`, dropping them.
    fn remove_worktree(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::WorktreeRemove(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let branch = d.branch.clone().filter(|_| d.delete_branch);
        let force = d.changes.is_some();
        let sent = self.send_worktree_remove(machine, path, branch, force);
        if let Some(Dialog::WorktreeRemove(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// Opens the confirmation dialog listing sessions started outside Gasho in `worktree_path`.
    pub(super) fn ask_end_outside(&mut self, machine_id: &str, worktree_path: &str, cx: &mut Context<Self>) {
        let now = now_ms();
        let dialog = {
            let Some(live) = self.live_mut() else {
                return;
            };
            let Some(machine) = live.machines.list.iter().find(|m| m.id == machine_id) else {
                return;
            };
            if !machine.connected || !machine.can_end {
                return;
            }
            let sessions = build_outside_rows(machine, worktree_path, now);
            if sessions.is_empty() {
                return;
            }
            EndOutside {
                machine: machine.id.clone(),
                machine_name: machine.name.clone(),
                worktree_path: worktree_path.to_owned(),
                worktree_key: worktree::key(machine_id, worktree_path),
                sessions,
                busy: None,
                pending: Vec::new(),
                ended_so_far: Vec::new(),
                warnings: Vec::new(),
                error: None,
            }
        };
        self.open_dialog(Dialog::EndOutside(dialog), cx);
    }

    /// Leaves the currently viewed session if it was just ended, opening a remaining session in the same worktree
    /// (preferring one not still queued for ending in follow-up batches), or falling back to `Route::Worktree`.
    fn leave_ended_session(
        &mut self,
        machine: &str,
        worktree_path: &str,
        worktree_key: &str,
        ended: &[String],
        pending: &[String],
        cx: &mut Context<Self>,
    ) {
        if ended.is_empty() {
            return;
        }
        let next_entry = {
            let Some(live) = self.live_mut() else {
                return;
            };
            let viewing_ended = matches!(
                &live.route,
                Route::Session { machine: m, session_id }
                    if m == machine && ended.contains(session_id)
            );
            if !viewing_ended {
                return;
            }
            worktree::worktrees(&live.machines.list)
                .into_iter()
                .find(|e| e.key == worktree_key)
        };
        let next_session = next_entry.and_then(|mut entry| {
            let non_pending: Vec<_> = entry
                .sessions
                .iter()
                .filter(|s| !pending.contains(&s.session_id))
                .cloned()
                .collect();
            if !non_pending.is_empty() {
                entry.sessions = non_pending;
            }
            entry
                .session_to_open(self.last_opened.get(worktree_key).map(String::as_str))
                .map(str::to_owned)
        });
        let route = match next_session {
            Some(session_id) => Route::Session {
                machine: machine.to_owned(),
                session_id,
            },
            None => Route::Worktree {
                machine: machine.to_owned(),
                path: worktree_path.to_owned(),
            },
        };
        self.go(route, cx);
    }

    pub(super) fn confirm_end_outside(&mut self, cx: &mut Context<Self>) {
        let now = now_ms();
        let (machine_id, worktree_path, confirmed) = {
            let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
                return;
            };
            if d.busy.is_some() || d.sessions.is_empty() {
                return;
            }
            let confirmed: Vec<(String, Option<u32>, bool)> = d
                .sessions
                .iter()
                .map(|s| (s.session_id.clone(), s.pid, s.working))
                .collect();
            (d.machine.clone(), d.worktree_path.clone(), confirmed)
        };
        let refreshed = {
            let Some(live) = self.live_mut() else {
                return;
            };
            match live.machines.list.iter().find(|m| m.id == machine_id) {
                None => Err("対象の working server が見つかりません。"),
                Some(m) if !m.connected => Err("対象の working server がオフラインです。"),
                Some(m) if !m.can_end => Err("この working server では外部セッションの終了に対応していません。"),
                Some(m) => Ok(build_outside_rows(m, &worktree_path, now)),
            }
        };
        match refreshed {
            Err(msg) => {
                if let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
                    d.error = Some(msg.into());
                }
                cx.notify();
                return;
            }
            Ok(fresh) => {
                let same = fresh.len() == confirmed.len()
                    && fresh
                        .iter()
                        .zip(&confirmed)
                        .all(|(f, (id, pid, working))| f.session_id == *id && f.pid == *pid && f.working == *working);
                if fresh.is_empty() {
                    let prior = self.live_mut().and_then(|l| match l.dialog.as_mut() {
                        Some(Dialog::EndOutside(d)) if !d.ended_so_far.is_empty() => {
                            let warning = (!d.warnings.is_empty()).then(|| d.warnings.join(" / "));
                            Some((
                                d.worktree_key.clone(),
                                outside::end_notice(d.ended_so_far.len(), warning.as_deref()),
                            ))
                        }
                        Some(Dialog::EndOutside(d)) => {
                            d.sessions = fresh;
                            d.error = Some("終了できる外部セッションはもうありません。".into());
                            None
                        }
                        _ => None,
                    });
                    if let Some((worktree_key, notice)) = prior {
                        if let Some(live) = self.live_mut() {
                            live.dialog = None;
                        }
                        self.outside_notices.insert(worktree_key, notice.into());
                    }
                    cx.notify();
                    return;
                }
                if !same {
                    if let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
                        d.sessions = fresh;
                        d.error = Some(
                            "対象の会話や作業状態が変わりました。一覧を確認してから、もう一度「終了する」を押してください。"
                                .into(),
                        );
                    }
                    cx.notify();
                    return;
                }
            }
        }
        let mut pending: Vec<String> = confirmed.into_iter().map(|(id, _, _)| id).collect();
        let session_ids = take_end_batch(&mut pending);
        let sent = self.send_command(|request_id| ClientToHub::SessionEnd {
            request_id,
            machine: machine_id,
            session_ids,
        });
        if let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.pending = pending;
                    d.error = None;
                }
                Err(e) => {
                    d.pending.clear();
                    d.error = Some(e);
                }
            }
        }
        cx.notify();
    }

    /// A session tab's menu: the session opens, and its header renames, forks or asks to remove it.
    fn session_action(
        &mut self,
        machine: &str,
        session_id: &str,
        action: SessionAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_session(machine, session_id, cx);
        match action {
            SessionAction::Rename => {
                self.header_open = true;
                self.start_rename(window, cx);
            }
            SessionAction::Fork => self.fork(cx),
            SessionAction::Remove => {
                self.header_open = true;
                self.ask_remove(cx);
            }
        }
    }

    /// What an answer changes in the dialog open.
    pub(super) fn dialog_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(dialog) = &mut live.dialog else {
            return;
        };
        match dialog {
            Dialog::Repos(d) => {
                let Some(request) = d.busy.take_if(|r| r.request_id == request_id) else {
                    return;
                };
                if result.ok {
                    let notice = match request.action {
                        RepoAction::Register { .. } => {
                            let registered = result.path.as_deref().unwrap_or(&request.path);
                            format!("登録しました：{registered}")
                        }
                        RepoAction::Unregister => format!("解除しました：{}", request.path),
                    };
                    d.notice = Some(with_warning(&notice, &result.warning));
                    if matches!(request.action, RepoAction::Register { typed: true }) {
                        self.set_value(REPO_PATH, "", cx);
                    }
                } else {
                    d.error = Some(failed("できませんでした", result));
                }
            }
            Dialog::Clone(d) => match d.running.take_if(|(_, r)| r == request_id) {
                Some((CloneStep::Clone, _)) => match result.path.clone().filter(|_| result.ok) {
                    None => d.error = Some(failed("clone できませんでした", result)),
                    Some(path) => {
                        d.cloned = Some(path.clone());
                        let machine = d.machine.clone();
                        let sent = self.send_command(|request_id| ClientToHub::RepoRegister {
                            request_id,
                            machine,
                            path: path.clone(),
                        });
                        if let Some(Dialog::Clone(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
                            match sent {
                                Ok(request_id) => d.running = Some((CloneStep::Register, request_id)),
                                Err(e) => {
                                    d.unfinished = Some(("clone できましたが、登録できませんでした".into(), path, e))
                                }
                            }
                        }
                    }
                },
                Some((CloneStep::Register, _)) => {
                    if result.ok {
                        let path = result.path.clone().or(d.cloned.clone()).unwrap_or_default();
                        live.dialog = None;
                        self.message = Some(format!("clone して登録しました：{path}").into());
                    } else {
                        d.unfinished = Some((
                            "clone できましたが、登録できませんでした".into(),
                            d.cloned.clone().unwrap_or_default(),
                            failed("登録できませんでした", result),
                        ));
                    }
                }
                None => return,
            },
            Dialog::WorktreeName(d) => {
                if d.busy.take_if(|r| r == request_id).is_none() {
                    return;
                }
                if result.ok {
                    live.dialog = None;
                } else {
                    d.error = Some(failed("名前を変えられませんでした", result));
                }
            }
            Dialog::WorktreeNames(d) => {
                let Some(at) = d.busy.iter().position(|(r, _)| r == request_id) else {
                    return;
                };
                let (_, key) = d.busy.remove(at);
                if result.ok {
                    d.answered.push(key);
                } else {
                    d.failed.insert(key, failed("名前を変えられませんでした", result));
                }
                if d.busy.is_empty() {
                    if d.failed.is_empty() {
                        live.dialog = None;
                    } else {
                        d.renamed.extend(d.answered.drain(..));
                    }
                }
            }
            Dialog::WorktreeRemove(d) => {
                if d.busy.take_if(|r| r == request_id).is_none() {
                    return;
                }
                if result.ok {
                    let (machine, path) = (d.machine.clone(), d.path.clone());
                    let mut ended: Vec<String> = d.sessions.iter().map(|(id, _, _)| id.clone()).collect();
                    ended.extend(result.ended.iter().cloned());
                    live.dialog = None;
                    let shows = shows_removed_worktree(&live.route, &machine, &path, &ended);
                    if let Some(warning) = result.warning.clone() {
                        self.message = Some(warning.into());
                    }
                    if shows {
                        self.go(Route::Home, cx);
                    }
                } else {
                    d.sessions.retain(|(id, _, _)| !result.ended.contains(id));
                    match result.changes {
                        Some(changes) => {
                            d.error = Some(
                                format!(
                                    "{}があるため、削除していません。削除すると、これらは失われます。",
                                    changes_text(&changes)
                                )
                                .into(),
                            );
                            d.changes = Some(changes);
                        }
                        None => d.error = Some(failed("削除できませんでした", result)),
                    }
                }
            }
            Dialog::BulkRemove(_) => {
                self.bulk_remove_result(request_id, result, cx);
                return;
            }
            Dialog::EndOutside(d) => {
                if d.busy.take_if(|r| r == request_id).is_none() {
                    return;
                }
                if !result.ended.is_empty() {
                    d.ended_so_far.extend(result.ended.iter().cloned());
                    d.sessions.retain(|s| !result.ended.contains(&s.session_id));
                }
                let ended_this_batch = result.ended.clone();
                let machine = d.machine.clone();
                let worktree_path = d.worktree_path.clone();
                let worktree_key = d.worktree_key.clone();
                if result.ok {
                    if let Some(warning) = result.warning.as_deref().filter(|w| !w.is_empty()) {
                        d.warnings.push(warning.to_owned());
                    }
                    if !d.pending.is_empty() {
                        let next_batch = take_end_batch(&mut d.pending);
                        let still_pending: Vec<String> = next_batch.iter().chain(&d.pending).cloned().collect();
                        if !ended_this_batch.is_empty()
                            && let Some(m) = live.machines.list.iter_mut().find(|m| m.id == machine)
                        {
                            m.sessions.retain(|s| !ended_this_batch.contains(&s.session_id));
                        }
                        self.leave_ended_session(
                            &machine,
                            &worktree_path,
                            &worktree_key,
                            &ended_this_batch,
                            &still_pending,
                            cx,
                        );
                        let sent = self.send_command(|request_id| ClientToHub::SessionEnd {
                            request_id,
                            machine,
                            session_ids: next_batch,
                        });
                        if let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
                            match sent {
                                Ok(request_id) => d.busy = Some(request_id),
                                Err(e) => {
                                    d.pending.clear();
                                    d.error = Some(e);
                                }
                            }
                        }
                    } else {
                        let ended_all = std::mem::take(&mut d.ended_so_far);
                        let warning = (!d.warnings.is_empty()).then(|| d.warnings.join(" / "));
                        let notice = outside::end_notice(ended_all.len(), warning.as_deref());
                        if let Some(m) = live.machines.list.iter_mut().find(|m| m.id == machine) {
                            m.sessions.retain(|s| !ended_all.contains(&s.session_id));
                        }
                        live.dialog = None;
                        self.outside_notices.insert(worktree_key.clone(), notice.into());
                        self.leave_ended_session(&machine, &worktree_path, &worktree_key, &ended_all, &[], cx);
                    }
                } else {
                    d.pending.clear();
                    d.error = Some(failed("終了できませんでした", result));
                    if !ended_this_batch.is_empty()
                        && let Some(m) = live.machines.list.iter_mut().find(|m| m.id == machine)
                    {
                        m.sessions.retain(|s| !ended_this_batch.contains(&s.session_id));
                    }
                    self.leave_ended_session(&machine, &worktree_path, &worktree_key, &ended_this_batch, &[], cx);
                }
            }
            // Answered over HTTP, in `devices`.
            Dialog::DeviceRename(_) | Dialog::DeviceRevoke(_) => return,
        }
        cx.notify();
    }
}

fn shows_removed_worktree(route: &Route, machine: &str, path: &str, ended: &[String]) -> bool {
    match route {
        Route::Worktree { machine: m, path: p } => m == machine && p == path,
        Route::Session { machine: m, session_id } => m == machine && ended.contains(session_id),
        _ => false,
    }
}
