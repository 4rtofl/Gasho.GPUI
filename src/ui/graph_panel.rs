// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use crate::ui::theme::{EMERALD_TEXT, HIGHLIGHT, Shade, Tint, rgb};
use crate::ui::touch::{ScrollsAcross as _, ScrollsDown as _};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use gasho_gpui::graph_layout::{GraphLayout, GraphRow, LANE_COLORS, layout_graph};
use gasho_gpui::hub::{branch_url, encode_uri_component};
use gasho_gpui::i18n;
use gasho_gpui::local_time;
use gasho_gpui::state::{GitBranch, GitChanges, GitCommit, GitGraph, SessionInfo};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::by_name;
use gpui::{
    AnyElement, Bounds, Context, Div, FontWeight, IntoElement, LayoutDirection, PathBuilder, Pixels, Point, Rgba,
    ScrollHandle, SharedString, Stateful, Window, canvas, div, fill, linear_color_stop, linear_gradient, point,
    prelude::*, px, size,
};

use gasho_gpui::motion::Tween;

use super::Root;
use super::anim::{self, GroupHoverExt, HoverColors, HoverColorsExt, Hovered, Slots, Turn};
use super::dock_panel::{Heading, panel_button};
use super::fonts::mono_text;
use super::icons::icon;
use super::lazy_rows::lazy_rows;
use super::scrollbar::ScrollbarsExt;
use super::theme::{
    AMBER, AMBER_300, BACKGROUND, EMERALD, EMERALD_300, EMERALD_400, EMERALD_950, FOREGROUND, MONO, MUTED_FG,
    MUTED_ON_GRAY, RADIUS_SM, RADIUS_XL, RED_400, SKY, SKY_300, TwText, alpha, border,
};
use super::tooltip;

/// The lanes' colors in Light, in the order of [`LANE_COLORS`]: each hue deep enough to be seen on white.
const LIGHT_LANES: [u32; LANE_COLORS.len()] = [
    0x2563eb, 0x059669, 0xdb2777, 0xd97706, 0x7c3aed, 0x0891b2, 0xea580c, 0x65a30d,
];
const LANE_WIDTH: f32 = 14.;
const LANE_PAD: f32 = 4.;
const ROW_HEIGHT: f32 = 32.;
const MID: f32 = ROW_HEIGHT / 2.;
/// The panel body's padding on each side (`p_4`); the commit rows get the panel's width less these.
const BODY_PADDING: f32 = 16.;
/// From this body width the short id gets a column (gasho-web's `@md`, 28rem).
const COLUMNS_MIN_WIDTH: f32 = 448.;
/// From this body width the author gets a column (gasho-web's `@3xl`, 48rem): wider than a docked panel gets (620px),
/// and than a window narrow enough to show the panel in the conversation's place.
const AUTHOR_COLUMN_MIN_WIDTH: f32 = 768.;
const AUTHOR_WIDTH: f32 = 128.;
/// How much of a commit's line fades out at its right, to show there is more of it (gasho-web's `FADE`, 1.5rem).
const FADE_WIDTH: f32 = 24.;

/// Which graph: of the session's repository at its machine, or of the repository `repo` in its folder.
type GraphKey = (String, String, Option<String>);

pub(super) struct GraphPanel {
    shown: Option<Shown>,
    pub error: Option<String>,
    pub loading: bool,
    branches_open: bool,
    /// When `shown` was read.
    at: Option<f64>,
    /// The graph shown.
    key: Option<GraphKey>,
    /// The graphs read before, by their key, shown at once when opened again while they are read afresh (gasho-web's
    /// `graphs` in its store).
    read: HashMap<GraphKey, (Shown, f64)>,
}

/// A graph read, and where its commits are drawn: worked out as it is read rather than each time it is drawn.
struct Shown {
    graph: GitGraph,
    layout: GraphLayout,
    /// How far each commit's line is scrolled sideways, kept while the commit is scrolled out of view.
    subjects: Vec<ScrollHandle>,
}

impl Default for GraphPanel {
    fn default() -> Self {
        Self::new(true)
    }
}

impl GraphPanel {
    /// No graph yet, its list of branches open or folded as it was left (`gasho.branchList`).
    pub(super) fn new(branches_open: bool) -> Self {
        Self {
            shown: None,
            error: None,
            loading: false,
            branches_open,
            at: None,
            key: None,
            read: HashMap::new(),
        }
    }

    pub(super) fn branches_open(&self) -> bool {
        self.branches_open
    }

    /// Shows the graph `key` (none, while the panel shows none): the one read of it before, at once, while it is read
    /// again. The one shown until now is kept for when it is opened again.
    pub(super) fn open(&mut self, key: Option<GraphKey>) {
        if self.key == key {
            return;
        }
        if let (Some(old), Some(shown)) = (self.key.take(), self.shown.take()) {
            self.read.insert(old, (shown, self.at.unwrap_or_default()));
        }
        self.error = None;
        self.loading = false;
        let (shown, at) = key
            .as_ref()
            .and_then(|key| self.read.remove(key))
            .map_or((None, None), |(shown, at)| (Some(shown), Some(at)));
        self.shown = shown;
        self.at = at;
        self.key = key;
    }

    /// Shows `graph`, the commits of the graph read before, if any, kept scrolled as far sideways as they were.
    pub(super) fn show(&mut self, graph: GitGraph) {
        let mut subjects = self.shown.take().map(|shown| shown.subjects).unwrap_or_default();
        subjects.resize_with(graph.commits.len(), ScrollHandle::new);
        self.shown = Some(Shown {
            layout: layout_graph(&graph.commits),
            subjects,
            graph,
        });
        self.at = Some(now_ms());
    }
}

impl Root {
    pub(super) fn toggle_graph_branches(&mut self, cx: &mut Context<Self>) {
        let folded = self.dock.update(cx, |dock, cx| {
            cx.notify();
            dock.graph.branches_open = !dock.graph.branches_open;
            !dock.graph.branches_open
        });
        if let Err(e) = self.save_config(|saved| saved.panel_flags.branches_folded = folded) {
            self.notice = Some(i18n::text_with("graph-branches-not-kept", [("error", e.into())]).into());
            cx.notify();
        }
    }
}

/// The panel's title, the folder of the repository it shows, and its buttons: GitHub's page of it, and reloading.
pub(super) fn heading(
    session: &SessionInfo,
    connected: bool,
    repo: Option<&str>,
    panel: &GraphPanel,
    layer: &Slots,
    cx: &Context<Root>,
) -> Heading {
    let selected = repo.or_else(|| session.repos.first().map(|item| item.path.as_str()));
    let reload_repo = selected.map(str::to_owned);
    let can_reload = connected && !panel.loading;
    let graph = panel.shown.as_ref().map(|shown| &shown.graph);
    let root = graph
        .map(|graph| graph.root.clone())
        .unwrap_or_else(|| session.cwd.clone());
    let github = graph.and_then(github_url).map(|url| {
        let url = url.to_owned();
        panel_button("graph-github", true)
            .debug_selector(|| "graph-github".into())
            .text_color(FOREGROUND())
            .child("GitHub")
            .child(icon("external-link", 14., FOREGROUND()))
            .on_click(move |_, _, cx| cx.open_url(&url))
            .into_any_element()
    });
    // Its arrows alone, as gasho-web's (`aria-label` and `title` 「再読み込み」), turning while it is read.
    let reload = panel_button("graph-reload", can_reload)
        .debug_selector(|| "graph-reload".into())
        .tooltip(tooltip::text(i18n::text("common-reload")))
        .child(if panel.loading {
            anim::spinner("graph-reload-spin", "refresh-cw", 14., anim::dimmed(FOREGROUND()))
                .over(layer)
                .into_any_element()
        } else {
            icon("refresh-cw", 14., FOREGROUND()).into_any_element()
        })
        .when(can_reload, |button| {
            button.on_click(cx.listener(move |this, _, _, cx| this.open_graph(reload_repo.clone(), cx)))
        })
        .into_any_element();
    Heading {
        title: i18n::text("graph-title").into(),
        subtitle: Some(root.into()),
        actions: github.into_iter().chain([reload]).collect(),
        own: None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    session: &SessionInfo,
    connected: bool,
    offline: Option<String>,
    repo: Option<&str>,
    panel: &GraphPanel,
    panel_width: f32,
    alone: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let columns = Columns::of(panel_width);
    let selected = repo.or_else(|| session.repos.first().map(|item| item.path.as_str()));
    let graph = panel.shown.as_ref().map(|shown| &shown.graph);
    let heading = (!alone).then(|| heading(session, connected, repo, panel, layer, cx));
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .children(heading.map(|heading| heading.beside(cx)))
        .child(
            div()
                .id("graph-body")
                .flex_1()
                .min_h_0()
                .scroll_down()
                .restrict_scroll_to_axis()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .p_4()
                        .when(session.repos.len() > 1, |body| {
                            body.child(repo_tabs(session, selected, cx))
                        })
                        .child(
                            div()
                                .debug_selector(|| "graph-content".into())
                                .flex()
                                .flex_col()
                                .gap_5()
                                .when_some(graph, |body, graph| body.child(summary(graph, panel.at)))
                                .when_some(offline, |body, offline| body.child(status(&offline, MUTED_FG())))
                                .when_some(panel.error.as_ref(), |body, error| body.child(status(error, RED_400)))
                                .when(graph.is_none() && panel.loading, |body| {
                                    body.child(status(&i18n::text("common-loading"), MUTED_FG()))
                                })
                                .when_some(panel.shown.as_ref(), |body, shown| {
                                    body.child(branch_list(&shown.graph, panel.branches_open, cx))
                                        .child(commits(&shown.graph, columns, cx))
                                }),
                        ),
                )
                .scrollbars(),
        )
}

fn status(message: &str, color: impl Tint) -> Div {
    div().tw_text_sm().text_color(color.tint()).child(message.to_owned())
}

/// One tab per repository in the session's folder, atop what the panel shows and scrolled with it, as gasho-web's
/// `RepoTabs` (`-mx-4 mb-4 flex gap-1 overflow-x-auto border-b px-4`): its line runs out to the panel's edges, under the
/// body's padding. A tab's underline lies on that line (`-mb-px border-b-2`); gpui draws a border over what its element
/// holds, so the line is drawn under the tabs rather than as their row's border.
fn repo_tabs(session: &SessionInfo, selected: Option<&str>, cx: &Context<Root>) -> Div {
    div()
        .debug_selector(|| "graph-repos".into())
        .relative()
        .flex()
        .flex_col()
        .mx(px(-BODY_PADDING))
        .mb_4()
        .child(div().absolute().left_0().right_0().bottom_0().h(px(1.)).bg(border()))
        .child(
            div()
                .id("graph-repos")
                .flex()
                .gap_1()
                .px_4()
                .scroll_across()
                // The wheel turned over the tabs scrolls the panel, as over gasho-web's.
                .restrict_scroll_to_axis()
                .children(session.repos.iter().enumerate().map(|(index, repo)| {
                    let path = repo.path.clone();
                    let active = selected == Some(path.as_str());
                    let text = if active { FOREGROUND() } else { MUTED_FG() };
                    div()
                        .id(("graph-repo", index))
                        .flex_none()
                        .px_3()
                        .py_2()
                        .border_b_2()
                        .border_color(if active {
                            rgb(FOREGROUND()).into()
                        } else {
                            gpui::transparent_black()
                        })
                        .tw_text_sm()
                        .whitespace_nowrap()
                        .text_color(rgb(text))
                        .cursor_pointer()
                        .hover_colors(HoverColors::default().text(rgb(text), rgb(FOREGROUND())))
                        .child(path.clone())
                        // As gasho-web's: another repository replaces the place.
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.replacing(cx, |this, cx| this.open_graph(Some(path.clone()), cx))
                        }))
                })),
        )
}

fn summary(graph: &GitGraph, at: Option<f64>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(icon("git-branch", 14., MUTED_FG()))
                .child(
                    graph
                        .head
                        .clone()
                        .unwrap_or_else(|| i18n::text("graph-detached").into()),
                ),
        )
        .when_some(graph.changes.as_ref(), |summary, changes| {
            summary.child(changes_label(changes))
        })
        .when_some(at, |summary, at| {
            let time = local_time::clock_time(at, local_time::offset_seconds((at / 1000.) as i64));
            summary.child(i18n::text_with("graph-read-at", [("time", time.into())]))
        })
}

fn changes_label(changes: &GitChanges) -> String {
    let counts = [
        ("graph-staged", changes.staged),
        ("graph-unstaged", changes.unstaged),
        ("graph-untracked", changes.untracked),
    ];
    let parts: Vec<_> = counts
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(id, count)| i18n::text_with(id, [("count", i18n::plain(count))]))
        .collect();
    if parts.is_empty() {
        i18n::text("graph-no-changes").into()
    } else {
        i18n::text_with("graph-changes", [("changes", i18n::dotted(parts).into())])
    }
}

fn github_url(graph: &GitGraph) -> Option<&str> {
    graph
        .github
        .as_ref()
        .map(|repo| repo.url.as_str())
        .filter(|url| !url.is_empty())
}

fn branch_list(graph: &GitGraph, open: bool, cx: &Context<Root>) -> Div {
    let head = graph.head.as_deref();
    let tracked: HashSet<_> = graph
        .branches
        .iter()
        .filter(|branch| !branch.remote)
        .filter_map(|branch| branch.upstream.as_deref())
        .collect();
    let mut branches: Vec<_> = graph
        .branches
        .iter()
        .filter(|branch| !branch.remote || !tracked.contains(branch.name.as_str()))
        .collect();
    // Local branches first, the one checked out at their top, then the remote ones, each by `localeCompare`.
    branches.sort_by(|a, b| {
        (a.remote, head != Some(a.name.as_str()))
            .cmp(&(b.remote, head != Some(b.name.as_str())))
            .then_with(|| by_name(&a.name, &b.name))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .id("graph-branches")
                .flex()
                .items_center()
                .gap_1()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .child(anim::chevron(
                    "graph-branches-chevron",
                    Turn::Quarter,
                    open,
                    16.,
                    MUTED_FG(),
                    Tween::TRANSITION,
                ))
                .child(i18n::text_with(
                    "graph-branches",
                    [("count", i18n::plain(branches.len()))],
                ))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_graph_branches(cx))),
        )
        .when(open && !branches.is_empty(), |section| {
            section.child(list().children(branches.iter().enumerate().map(|(index, branch)| {
                branch_row(
                    graph,
                    branch,
                    index,
                    !branch.remote && head == Some(branch.name.as_str()),
                )
            })))
        })
}

fn list() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .overflow_hidden()
}

fn branch_row(graph: &GitGraph, branch: &GitBranch, index: usize, head: bool) -> Div {
    let remote = if branch.remote {
        Some(branch.name.as_str())
    } else {
        branch.upstream.as_deref().filter(|_| !branch.upstream_gone)
    };
    let url = github_url(graph)
        .zip(remote.and_then(|name| name.strip_prefix("origin/")))
        .map(|(url, branch)| branch_url(url, branch));
    // The icon's color (gasho-web's `BranchRow`); the name is in the text's.
    let color = if head {
        rgb(EMERALD_400)
    } else if branch.remote {
        rgb(SKY_300)
    } else {
        MUTED_FG()
    };
    let link = SharedString::from(format!("graph-branch-link/{index}"));
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .text_size(px(13.))
        .when(index != 0, |row| row.border_t_1().border_color(border()))
        .when(head, |row| row.bg(head_background()))
        .child(div().flex_none().child(icon(
            if branch.remote { "cloud" } else { "git-branch" },
            14.,
            rgb(color),
        )))
        .child(
            div()
                .id(("graph-branch-name", index))
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .tooltip(tooltip::text(branch.name.clone()))
                .child(mono_text(branch.name.clone())),
        )
        .when(head, |row| {
            row.child(
                div()
                    .flex_none()
                    .rounded(px(RADIUS_SM))
                    .bg(alpha(EMERALD, 0x26))
                    .px(px(6.))
                    .text_size(px(11.))
                    .text_color(rgb(EMERALD_300))
                    .child(i18n::text("graph-checked-out")),
            )
        })
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .tw_text_xs()
                .text_color(muted(head))
                .when(!branch.remote, |row| row.child(upstream_state(branch, index)))
                .when_some(url, |row, url| {
                    row.child(
                        div()
                            .id(link.clone())
                            .flex_none()
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .rounded(px(RADIUS_SM))
                            .tooltip(tooltip::text(i18n::text("graph-open-on-github")))
                            .hover_group(link.clone())
                            .hover_now(|button| button.bg(HIGHLIGHT()))
                            .child(
                                icon("external-link", 14., muted(head))
                                    .group_hover_now(link, |icon| icon.text_color(FOREGROUND())),
                            )
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                }),
        )
}

/// How the branch `index` stands to its upstream (gasho-web's `UpstreamState`), each part saying what it means.
fn upstream_state(branch: &GitBranch, index: usize) -> Stateful<Div> {
    let state = div()
        .id(("graph-upstream", index))
        .flex_none()
        .flex()
        .gap_2()
        .tabular_nums();
    let ahead = branch.ahead.unwrap_or(0);
    let behind = branch.behind.unwrap_or(0);
    let upstream = branch.upstream.clone().unwrap_or_default();
    if branch.upstream_gone {
        state
            .tooltip(tooltip::text(i18n::text_with(
                "graph-upstream-gone-tip",
                [("upstream", upstream.into())],
            )))
            .child(i18n::text("graph-upstream-gone"))
    } else if branch.upstream.is_none() {
        state.child(i18n::text("graph-no-upstream"))
    } else if ahead == 0 && behind == 0 {
        state
            .tooltip(tooltip::text(i18n::text_with(
                "graph-in-sync-tip",
                [("upstream", upstream.into())],
            )))
            .child(i18n::text("graph-in-sync"))
    } else {
        state
            .when(ahead > 0, |state| {
                state.child(
                    div()
                        .id(("graph-ahead", index))
                        .text_color(rgb(AMBER_300))
                        .tooltip(tooltip::text(i18n::text_with(
                            "graph-ahead",
                            [("count", i18n::plain(ahead)), ("upstream", upstream.as_str().into())],
                        )))
                        .child(format!("↑{ahead}")),
                )
            })
            .when(behind > 0, |state| {
                state.child(
                    div()
                        .id(("graph-behind", index))
                        .text_color(rgb(SKY_300))
                        .tooltip(tooltip::text(i18n::text_with(
                            "graph-behind",
                            [("count", i18n::plain(behind)), ("upstream", upstream.as_str().into())],
                        )))
                        .child(format!("↓{behind}")),
                )
            })
    }
}

/// Which columns the commits get beside their line, by the panel's width (gasho-web's container queries).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Columns {
    /// The short id (`@md`).
    id: bool,
    /// The author (`@3xl`).
    author: bool,
}

impl Columns {
    fn of(panel_width: f32) -> Self {
        let body = panel_width - BODY_PADDING * 2.;
        Self {
            id: body >= COLUMNS_MIN_WIDTH,
            author: body >= AUTHOR_COLUMN_MIN_WIDTH,
        }
    }
}

fn commits(graph: &GitGraph, columns: Columns, cx: &Context<Root>) -> Div {
    let section = div().flex().flex_col().gap_2().child(
        div()
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .child(i18n::text("graph-commits")),
    );
    if graph.commits.is_empty() {
        return section.child(status(&i18n::text("graph-no-commits"), MUTED_FG()));
    }
    section
        .child(list().py_1().child(lazy_rows(
            graph.commits.len(),
            cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                (root.dock.read(cx).graph)
                    .shown
                    .as_ref()
                    .map_or_else(Vec::new, |shown| commit_rows(shown, rows, columns))
            }),
        )))
        .when(graph.truncated, |section| {
            section.child(div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text_with(
                "graph-truncated",
                [("count", i18n::plain(graph.commits.len()))],
            )))
        })
}

/// The ground of the head's rows: `bg-emerald-500/[0.07]` over the panel's, as the one color it comes to. The middle of
/// a merge's dot and the end of a line that fades out are drawn in it, over what they are to hide.
pub(super) fn head_background() -> Rgba {
    BACKGROUND().blend(Rgba {
        a: 0.07,
        ..rgb(EMERALD)
    })
}

/// The gray of the words on a row: of the head's, if it is.
fn muted(head: bool) -> Rgba {
    if head { MUTED_ON_GRAY() } else { MUTED_FG() }
}

fn commit_rows(shown: &Shown, rows: Range<usize>, columns: Columns) -> Vec<AnyElement> {
    let graph = &shown.graph;
    let upstreams: HashMap<_, _> = graph
        .branches
        .iter()
        .filter(|branch| !branch.remote)
        .filter_map(|branch| Some((branch.name.as_str(), branch.upstream.as_deref()?)))
        .collect();
    let now = now_ms();
    rows.map(|index| {
        commit_row(
            graph,
            &graph.commits[index],
            shown.layout.rows[index].clone(),
            shown.layout.lane_count,
            &upstreams,
            index,
            now,
            columns,
            &shown.subjects[index],
        )
        .into_any_element()
    })
    .collect()
}

#[allow(clippy::too_many_arguments)]
fn commit_row(
    graph: &GitGraph,
    commit: &GitCommit,
    row: GraphRow,
    lane_count: usize,
    upstreams: &HashMap<&str, &str>,
    index: usize,
    now: f64,
    columns: Columns,
    subject: &ScrollHandle,
) -> Div {
    let head = graph.head_hash.as_deref() == Some(commit.hash.as_str());
    let ground = if head { head_background() } else { BACKGROUND() };
    let author = || {
        div()
            .flex_none()
            .whitespace_nowrap()
            .tw_text_xs()
            .text_color(muted(head))
            .child(commit.author.clone())
    };
    // Read from the other side than the screens are, it would start out of view in a row too short for it.
    let cut =
        i18n::reads_right_to_left() && LayoutDirection::of_text(&commit.subject) == Some(LayoutDirection::LeftToRight);
    let said = div()
        .id(("graph-subject-text", index))
        .debug_selector(move || format!("graph-subject-{index}"))
        .child(commit.subject.clone())
        .map(|said| {
            if cut {
                said.min_w_0().truncate().tooltip(tooltip::text(commit.subject.clone()))
            } else {
                said.flex_none().whitespace_nowrap()
            }
        });
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(ROW_HEIGHT))
        .pr_3()
        .text_size(px(13.))
        .when(head, |row| row.bg(head_background()))
        .child(lanes(row, lane_count, head))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(
                    // A flex row, so the line keeps its whole width: GPUI scrolls only as far as the direct child
                    // reaches.
                    div()
                        .id(("graph-subject", index))
                        .flex()
                        .min_w_0()
                        .scroll_across()
                        .track_scroll(subject)
                        .map(|mut subject| {
                            // The wheel scrolls the list, not this row sideways, as Web's `overflow-x-auto`.
                            subject.style().restrict_scroll_to_axis = Some(true);
                            subject
                        })
                        .child(
                            div()
                                .flex()
                                .map(|line| if cut { line.w_full() } else { line.flex_none() })
                                .items_center()
                                .gap(px(6.))
                                .pl_1()
                                .pr_6()
                                .children(refs(commit, index, head, graph.head.as_deref(), upstreams))
                                .child(said)
                                .when(!columns.author, |line| line.child(author().pl_2()))
                                .when(!columns.id, |line| line.child(short_hash(graph, commit, index, head))),
                        ),
                )
                // Its right edge fades out, to show there is more of it (`mask-image`).
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .h_full()
                        .w(px(FADE_WIDTH))
                        .bg(linear_gradient(
                            90.,
                            linear_color_stop(alpha(ground, 0), 0.),
                            linear_color_stop(rgb(ground), 1.),
                        )),
                ),
        )
        .when(columns.author, |line| {
            line.child(
                div()
                    .id(("graph-author", index))
                    .tooltip(tooltip::text(commit.author.clone()))
                    .child(author().w(px(AUTHOR_WIDTH)).pl_3().truncate()),
            )
        })
        .child(
            div()
                .id(("graph-commit-time", index))
                .w(px(time_width()))
                .flex_none()
                .whitespace_nowrap()
                .text_right()
                .tw_text_xs()
                .text_color(muted(head))
                .tooltip(tooltip::text(local_time::date_time(
                    commit.at,
                    local_time::offset_seconds((commit.at / 1000.) as i64),
                )))
                .child(relative_time(commit.at, now)),
        )
        .when(columns.id, |line| {
            line.child(
                div()
                    .w(px(64.))
                    .flex_none()
                    .flex()
                    .justify_end()
                    .child(short_hash(graph, commit, index, head)),
            )
        })
}

/// The width of the commits' times, one for all of them so that the authors stay in a column: more where the language
/// says a time at length (“59 minutes ago”).
fn time_width() -> f32 {
    const HOUR: f64 = 3_600_000.;
    let times = [59. / 60., 23., 48., 300. * 24.].map(|hours| relative_time(0., hours * HOUR).chars().count());
    match times.into_iter().max() {
        Some(letters @ 9..) => (6.6 * letters as f32).max(90.),
        _ => 64.,
    }
}

fn short_hash(graph: &GitGraph, commit: &GitCommit, index: usize, head: bool) -> Hovered<Stateful<Div>> {
    let url = github_url(graph).map(|url| format!("{url}/commit/{}", encode_uri_component(&commit.hash)));
    let short: String = commit.hash.chars().take(7).collect();
    let opens = url.is_some();
    div()
        .id(("graph-commit-link", index))
        .flex_none()
        .whitespace_nowrap()
        .tw_text_xs()
        .text_color(muted(head))
        .font_family(MONO)
        .child(short)
        .when(opens, |hash| {
            hash.tooltip(tooltip::text(i18n::text("graph-open-commit")))
        })
        .hover_now(move |hash| {
            if opens {
                hash.text_color(FOREGROUND()).underline()
            } else {
                hash
            }
        })
        .when_some(url, |hash, url| {
            hash.cursor_pointer().on_click(move |_, _, cx| cx.open_url(&url))
        })
}

/// The branches and tags at a commit (gasho-web's `Refs`): a local branch and the remote branch it tracks there make
/// one badge, with a cloud mark.
fn refs(
    commit: &GitCommit,
    index: usize,
    head: bool,
    head_branch: Option<&str>,
    upstreams: &HashMap<&str, &str>,
) -> Vec<Stateful<Div>> {
    let remote: HashSet<_> = commit
        .refs
        .iter()
        .filter(|reference| reference.kind == "remote")
        .map(|reference| reference.name.as_str())
        .collect();
    let synced: HashSet<_> = commit
        .refs
        .iter()
        .filter(|reference| reference.kind == "local")
        .filter_map(|reference| upstreams.get(reference.name.as_str()).copied())
        .filter(|upstream| remote.contains(upstream))
        .collect();
    let mut refs: Vec<_> = commit
        .refs
        .iter()
        .filter(|reference| reference.kind != "remote" || !synced.contains(reference.name.as_str()))
        .collect();
    let tone = |kind: &str, name: &str| {
        if kind == "local" && Some(name) == head_branch {
            "head"
        } else if kind == "local" {
            "local"
        } else if kind == "remote" {
            "remote"
        } else {
            "tag"
        }
    };
    refs.sort_by_key(|reference| match tone(&reference.kind, &reference.name) {
        "head" => 0,
        "local" => 1,
        "remote" => 2,
        _ => 3,
    });
    let mut badges = Vec::new();
    if head && head_branch.is_none() {
        badges.push(badge(
            (index, 0),
            "HEAD".into(),
            "head",
            false,
            i18n::text("graph-head-detached").into(),
        ));
    }
    badges.extend(refs.into_iter().enumerate().map(|(i, reference)| {
        let upstream = (reference.kind == "local")
            .then(|| upstreams.get(reference.name.as_str()).copied())
            .flatten();
        let on_remote = upstream.is_some_and(|upstream| synced.contains(upstream));
        let name = &reference.name;
        let title = match reference.kind.as_str() {
            "local" => {
                let checked_out = Some(name.as_str()) == head_branch;
                match upstream.filter(|_| on_remote) {
                    Some(upstream) => i18n::text_with(
                        if checked_out {
                            "graph-ref-checked-out-synced"
                        } else {
                            "graph-ref-synced"
                        },
                        [("name", name.as_str().into()), ("upstream", upstream.into())],
                    ),
                    None if checked_out => i18n::text_with("graph-ref-checked-out", [("name", name.as_str().into())]),
                    None => name.clone(),
                }
            }
            "remote" => i18n::text_with("graph-ref-remote", [("name", name.as_str().into())]),
            _ => i18n::text_with("graph-ref-tag", [("name", name.as_str().into())]),
        };
        badge(
            (index, i + 1),
            reference.name.clone(),
            tone(&reference.kind, &reference.name),
            on_remote,
            title,
        )
    }));
    badges
}

/// A branch's or a tag's badge (gasho-web's `RefBadge`: `rounded-md px-1.5 py-px font-mono text-[11px] font-medium
/// ring-1`, in its tone's colors), saying what it is under the pointer.
fn badge((commit, at): (usize, usize), label: String, tone: &str, on_remote: bool, title: String) -> Stateful<Div> {
    // The ground, the text and the ring of each tone (gasho-web's `TONE`).
    let (ground, text, ring) = match tone {
        "head" => (rgb(EMERALD_TEXT), EMERALD_950, rgb(EMERALD_400)),
        "local" => (alpha(EMERALD, 0x1a), EMERALD_300, alpha(EMERALD, 0x4d)),
        "remote" => (alpha(SKY, 0x1a), SKY_300, alpha(SKY, 0x40)),
        _ => (alpha(AMBER, 0x1a), AMBER_300, alpha(AMBER, 0x40)),
    };
    div()
        .id(SharedString::from(format!("graph-ref/{commit}/{at}")))
        .tooltip(tooltip::text(title))
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(RADIUS_SM))
        .border_1()
        .border_color(ring)
        .bg(ground)
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(text))
        .when(tone == "tag", |pill| pill.child(icon("tag", 12., rgb(text))))
        .child(div().whitespace_nowrap().font_family(MONO).child(mono_text(label)))
        .when(on_remote, |pill| pill.child(icon("cloud", 12., rgb(text)).opacity(0.8)))
}

fn lanes(row: GraphRow, lane_count: usize, head: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let at =
                |lane: usize, y: f32| bounds.origin + point(px(LANE_PAD + LANE_WIDTH * (lane as f32 + 0.5)), px(y));
            for lane in row.through {
                draw_edge(window, at(lane, 0.), at(lane, ROW_HEIGHT), lane % LANE_COLORS.len());
            }
            for lane in row.incoming {
                draw_edge(window, at(lane, 0.), at(row.lane, MID), lane % LANE_COLORS.len());
            }
            for edge in row.edges {
                draw_edge(window, at(edge.from, MID), at(edge.to, ROW_HEIGHT), edge.color);
            }
            let center = at(row.lane, MID);
            let color = lane_color(row.color);
            let background = if head { head_background() } else { BACKGROUND() };
            if head {
                // A ring of radius 7.5, its line 1.5 wide, at 60% (`r={7.5} strokeWidth={1.5} opacity={0.6}`).
                let outer = Bounds::new(center - point(px(8.25), px(8.25)), size(px(16.5), px(16.5)));
                window.paint_quad(gpui::quad(
                    outer,
                    px(8.25),
                    gpui::transparent_black(),
                    px(1.5),
                    alpha(color, 0x99),
                    gpui::BorderStyle::default(),
                ));
            }
            let radius = px(if head { 5. } else { 4. });
            if row.merge {
                // A circle drawn in the ground with a line 2 wide: a ring 1 outside the radius and 1 inside it.
                draw_dot(window, center, radius + px(1.), color);
                draw_dot(window, center, radius - px(1.), background);
            } else {
                draw_dot(window, center, radius, color);
            }
        },
    )
    .w(px(LANE_PAD * 2. + LANE_WIDTH * lane_count as f32))
    .h(px(ROW_HEIGHT))
    .flex_none()
}

fn lane_color(lane: usize) -> Shade {
    Shade::new(LANE_COLORS[lane], LIGHT_LANES[lane])
}

fn draw_edge(window: &mut Window, from: Point<Pixels>, to: Point<Pixels>, color: usize) {
    let mut path = PathBuilder::stroke(px(2.));
    path.move_to(from);
    if from.x == to.x {
        path.line_to(to);
    } else {
        path.cubic_bezier_to(to, point(from.x, to.y), point(to.x, from.y));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, rgb(lane_color(color)));
    }
}

fn draw_dot(window: &mut Window, center: Point<Pixels>, radius: Pixels, color: impl Tint) {
    let bounds = Bounds::new(center - point(radius, radius), size(radius * 2., radius * 2.));
    window.paint_quad(fill(bounds, color.tint()).corner_radii(radius));
}

#[cfg(test)]
mod tests {
    use gasho_gpui::state::GitCommit;

    use super::*;

    fn commit(hash: &str, parents: &[&str]) -> GitCommit {
        GitCommit {
            hash: hash.into(),
            parents: parents.iter().map(|parent| (*parent).into()).collect(),
            subject: format!("{hash} の件名"),
            author: "author".into(),
            at: 0.,
            refs: Vec::new(),
        }
    }

    fn graph(commits: Vec<GitCommit>) -> GitGraph {
        GitGraph {
            root: "/repo".into(),
            head: None,
            head_hash: None,
            branches: Vec::new(),
            commits,
            truncated: false,
            changes: None,
            github: None,
        }
    }

    #[test]
    fn a_graph_is_laid_out_as_it_is_read_and_again_when_read_again() {
        let mut panel = GraphPanel::default();
        let line = graph(vec![commit("b", &["a"]), commit("a", &[])]);
        panel.show(line.clone());
        let shown = panel.shown.as_ref().unwrap();
        assert_eq!(shown.layout, layout_graph(&line.commits));
        assert_eq!(shown.subjects.len(), 2);
        shown.subjects[1].set_offset(point(px(-40.), px(0.)));

        let merge = graph(vec![
            commit("m", &["b", "c"]),
            commit("c", &["a"]),
            commit("b", &["a"]),
            commit("a", &[]),
        ]);
        panel.show(merge.clone());
        let shown = panel.shown.as_ref().unwrap();
        assert_eq!(shown.graph, merge);
        assert_eq!(shown.layout, layout_graph(&merge.commits));
        assert_eq!(shown.layout.lane_count, 2);
        assert_eq!(shown.subjects.len(), 4);
        // Read again, the rows are scrolled sideways as before, as they are while the same rows are drawn.
        assert_eq!(shown.subjects[1].offset(), point(px(-40.), px(0.)));
        assert_eq!(shown.subjects[2].offset(), point(px(0.), px(0.)));
    }

    // 4rtofl/Gasho.Epic#1239 (4-18): gasho-web's `bg-emerald-500/[0.07]` over the ground, which a theme colors: the rows
    // of the head, and the middle of its dot where it merges.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_head_is_on_emerald_at_7_percent_over_the_theme_s_ground(app: &mut gpui::TestAppContext) {
        struct Rows(GraphPanel);
        impl gpui::Render for Rows {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let shown = self.0.shown.as_ref().expect("a graph");
                let main = GitBranch {
                    name: "main".into(),
                    remote: false,
                    hash: "m".into(),
                    upstream: None,
                    upstream_gone: false,
                    ahead: None,
                    behind: None,
                };
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(branch_row(&shown.graph, &main, 0, true))
                    .children(commit_rows(shown, 0..3, Columns::of(620.)))
            }
        }
        for (ground, head) in [("#0a0a0a", 0x091612ff_u32), ("#121314", 0x111f1bff)] {
            crate::ui::theme::set(&[("background".to_owned(), ground.to_owned())].into());
            let mut merge = graph(vec![commit("m", &["b", "a"]), commit("b", &["a"]), commit("a", &[])]);
            merge.head = Some("main".into());
            merge.head_hash = Some("m".into());
            let mut panel = GraphPanel::default();
            panel.show(merge);
            let (_, cx) = app.add_window_view(|_, _| Rows(panel));
            cx.run_until_parked();
            let boxes = crate::ui::parts::painted_boxes(cx);
            let on_head = boxes.iter().filter(|b| b.ground == head).count();
            assert_eq!(on_head, 3, "on {ground}: {boxes:?}");
        }
    }

    // 4rtofl/Gasho.Epic#1310: beside the lanes on the right, with its start in view where it is longer than the row.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_subject_in_english_is_cut_at_its_end_on_screens_read_from_the_right(app: &mut gpui::TestAppContext) {
        struct Rows(GraphPanel);
        impl gpui::Render for Rows {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let shown = self.0.shown.as_ref().expect("a graph");
                div().w(px(400.)).children(commit_rows(shown, 0..2, Columns::of(400.)))
            }
        }
        i18n::use_language_on_this_thread(&i18n::ARABIC);
        let mut commits = vec![commit("b", &["a"]), commit("a", &[])];
        commits[0].subject = "Trim the address before checking it, ".repeat(4);
        commits[1].subject = "Fix".into();
        let mut panel = GraphPanel::default();
        panel.show(graph(commits));
        let (_, cx) = app.add_window_view(|window, _| {
            window.set_layout_direction(LayoutDirection::RightToLeft);
            Rows(panel)
        });
        cx.simulate_resize(gpui::size(px(400.), px(200.)));
        cx.run_until_parked();
        let long = cx.debug_bounds("graph-subject-0").expect("drawn");
        let short = cx.debug_bounds("graph-subject-1").expect("drawn");
        assert!(long.left() > px(0.), "{long:?}");
        assert!(short.left() > px(200.), "{short:?}");
        assert_eq!(long.right(), short.right());
    }

    #[test]
    fn only_the_commits_asked_for_are_made() {
        let mut panel = GraphPanel::default();
        panel.show(graph(vec![commit("c", &["b"]), commit("b", &["a"]), commit("a", &[])]));
        let shown = panel.shown.as_ref().unwrap();
        assert_eq!(commit_rows(shown, 1..3, Columns::of(620.)).len(), 2);
        assert!(commit_rows(shown, 3..3, Columns::of(380.)).is_empty());
    }

    #[test]
    fn the_short_id_gets_a_column_from_web_md_width_and_the_author_from_3xl() {
        let of = |id, author| Columns { id, author };
        assert_eq!(Columns::of(380.), of(false, false));
        assert_eq!(
            Columns::of(COLUMNS_MIN_WIDTH + BODY_PADDING * 2. - 1.),
            of(false, false)
        );
        assert_eq!(Columns::of(COLUMNS_MIN_WIDTH + BODY_PADDING * 2.), of(true, false));
        // A docked panel is 620px at the widest: the author stays after the subject, as on gasho-web.
        assert_eq!(Columns::of(620.), of(true, false));
        assert_eq!(Columns::of(AUTHOR_COLUMN_MIN_WIDTH + BODY_PADDING * 2.), of(true, true));
    }

    #[test]
    fn a_graph_read_before_is_shown_at_once_when_opened_again() {
        let mut panel = GraphPanel::new(false);
        let key = |repo: &str| Some(("m1".to_owned(), "s1".to_owned(), Some(repo.to_owned())));
        panel.open(key("a"));
        assert!(panel.shown.is_none());
        panel.show(graph(vec![commit("a1", &[])]));
        let read_at = panel.at;
        assert!(read_at.is_some());

        panel.open(key("b"));
        assert!(panel.shown.is_none(), "another repository's graph is not read yet");
        assert!(panel.at.is_none());
        panel.loading = true;
        panel.error = Some("読み込めませんでした。".into());

        panel.open(key("a"));
        let shown = panel.shown.as_ref().expect("the graph read before is shown");
        assert_eq!(shown.graph.commits[0].hash, "a1");
        assert_eq!(panel.at, read_at);
        assert!(!panel.loading && panel.error.is_none(), "b's read is not a's");
        assert!(!panel.branches_open, "the branches stay as they were left");

        // Closed, the panel keeps it for when it opens again.
        panel.open(None);
        assert!(panel.shown.is_none());
        panel.open(key("a"));
        assert!(panel.shown.is_some());
    }

    #[test]
    fn branches_are_listed_by_locale_compare_local_ones_first() {
        let branch = |name: &str, remote: bool| GitBranch {
            name: name.into(),
            remote,
            hash: String::new(),
            upstream: None,
            upstream_gone: false,
            ahead: None,
            behind: None,
        };
        let mut names = [
            branch("Zeta", false),
            branch("alpha", false),
            branch("main", false),
            branch("origin/b", true),
        ];
        let head = Some("main");
        names.sort_by(|a, b| {
            (a.remote, head != Some(a.name.as_str()))
                .cmp(&(b.remote, head != Some(b.name.as_str())))
                .then_with(|| by_name(&a.name, &b.name))
        });
        let names: Vec<_> = names.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["main", "alpha", "Zeta", "origin/b"]);
    }
}
