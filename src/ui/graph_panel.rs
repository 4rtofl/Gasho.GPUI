use std::collections::{HashMap, HashSet};
use std::ops::Range;

use gasho_gpui::graph_layout::{GraphLayout, GraphRow, LANE_COLORS, layout_graph};
use gasho_gpui::hub::{branch_url, encode_uri_component};
use gasho_gpui::state::{GitBranch, GitChanges, GitCommit, GitGraph, SessionInfo};
use gasho_gpui::usage::{now_ms, relative_time};
use gpui::{
    AnyElement, Bounds, Context, Div, IntoElement, PathBuilder, Pixels, Point, ScrollHandle, Stateful, Window, canvas,
    div, fill, point, prelude::*, px, rgb, size,
};

use gasho_gpui::motion::Tween;

use super::Root;
use super::anim::{self, HoverColorsExt, Hovered, Slots, Turn};
use super::dock_panel::Heading;
use super::fonts::mono_text;
use super::icons::icon;
use super::lazy_rows::lazy_rows;
use super::theme::{
    BACKGROUND, DESTRUCTIVE, EMERALD, EMERALD_950, FOREGROUND, MONO, MUTED_FG, RADIUS_MD, RADIUS_XL, SKY,
    SURFACE_RAISED, TwText, border, soft,
};

const LANE_WIDTH: f32 = 14.;
const LANE_PAD: f32 = 4.;
const ROW_HEIGHT: f32 = 32.;
const MID: f32 = ROW_HEIGHT / 2.;
const HEAD_BACKGROUND: u32 = 0x091612;
/// The panel body's padding on each side (`p_4`); the commit rows get the panel's width less these.
const BODY_PADDING: f32 = 16.;
/// From this body width the author and the short id get columns, as Web's `@md` (28rem) gives the id one.
/// Web's author column waits for `@3xl` (48rem), wider than a docked panel ever gets (620px), so both switch here.
const COLUMNS_MIN_WIDTH: f32 = 448.;
const AUTHOR_WIDTH: f32 = 128.;

pub(super) struct GraphPanel {
    shown: Option<Shown>,
    pub error: Option<String>,
    pub loading: bool,
    branches_open: bool,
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
        Self {
            shown: None,
            error: None,
            loading: false,
            branches_open: true,
        }
    }
}

impl GraphPanel {
    /// Shows `graph`, the commits of the graph read before, if any, kept scrolled as far sideways as they were.
    pub(super) fn show(&mut self, graph: GitGraph) {
        let mut subjects = self.shown.take().map(|shown| shown.subjects).unwrap_or_default();
        subjects.resize_with(graph.commits.len(), ScrollHandle::new);
        self.shown = Some(Shown {
            layout: layout_graph(&graph.commits),
            subjects,
            graph,
        });
    }
}

impl Root {
    fn toggle_graph_branches(&mut self, cx: &mut Context<Self>) {
        self.graph.branches_open = !self.graph.branches_open;
        cx.notify();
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
    let actions = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .children(graph.and_then(github_url).map(|url| {
            let url = url.to_owned();
            header_button("graph-github", true)
                .child("GitHub")
                .child(icon("external-link", 14., rgb(MUTED_FG)))
                .on_click(move |_, _, cx| cx.open_url(&url))
        }))
        .child(
            header_button("graph-reload", can_reload)
                .child(if panel.loading {
                    anim::spinner("graph-reload-spin", "refresh-cw", 14., anim::dimmed(MUTED_FG))
                        .over(layer)
                        .into_any_element()
                } else {
                    icon("refresh-cw", 14., rgb(MUTED_FG)).into_any_element()
                })
                .child(if panel.loading {
                    "読み込み中…"
                } else {
                    "再読み込み"
                })
                .when(can_reload, |button| {
                    button.on_click(cx.listener(move |this, _, _, cx| this.open_graph(reload_repo.clone(), cx)))
                }),
        );
    Heading {
        title: "Git グラフ".into(),
        subtitle: Some(root.into()),
        actions: Some(actions.into_any_element()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    session: &SessionInfo,
    connected: bool,
    repo: Option<&str>,
    panel: &GraphPanel,
    panel_width: f32,
    alone: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let columns = has_columns(panel_width);
    let selected = repo.or_else(|| session.repos.first().map(|item| item.path.as_str()));
    let graph = panel.shown.as_ref().map(|shown| &shown.graph);
    let heading = (!alone).then(|| heading(session, connected, repo, panel, layer, cx));
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .children(heading.map(
            |Heading {
                 title,
                 subtitle,
                 actions,
             }| {
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .flex_none()
                    .border_b_1()
                    .border_color(border())
                    .px_4()
                    .pt_3()
                    .pb_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(icon("git-branch", 16., rgb(FOREGROUND)))
                                    .child(div().flex_1().min_w_0().truncate().child(title)),
                            )
                            .children(
                                subtitle
                                    .map(|root| div().truncate().tw_text_xs().text_color(rgb(MUTED_FG)).child(root)),
                            ),
                    )
                    .children(actions)
                    .child(
                        div()
                            .id("graph-close")
                            .size(px(28.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(RADIUS_MD))
                            .cursor_pointer()
                            .hover_now(|button| button.bg(rgb(SURFACE_RAISED)))
                            .child(icon("x", 16., rgb(MUTED_FG)))
                            .on_click(cx.listener(|this, _, _, cx| this.close_panel(cx))),
                    )
            },
        ))
        .when(session.repos.len() > 1, |panel| {
            panel.child(repo_tabs(session, selected, cx))
        })
        .child(
            div().id("graph-body").flex_1().min_h_0().overflow_y_scroll().child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_4()
                    .when(!connected, |body| {
                        body.child(status("作業サーバーはオフラインです。", MUTED_FG))
                    })
                    .when_some(panel.error.as_ref(), |body, error| {
                        body.child(status(error, DESTRUCTIVE))
                    })
                    .when(graph.is_none() && panel.loading, |body| {
                        body.child(status("読み込み中…", MUTED_FG))
                    })
                    .when_some(panel.shown.as_ref(), |body, shown| {
                        body.child(summary(&shown.graph))
                            .child(branch_list(&shown.graph, panel.branches_open, cx))
                            .child(commits(&shown.graph, columns, cx))
                    }),
            ),
        )
}

fn status(message: &str, color: u32) -> Div {
    div().tw_text_sm().text_color(rgb(color)).child(message.to_owned())
}

fn header_button(id: &'static str, enabled: bool) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .flex_none()
        .h(px(28.))
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .border_1()
        .border_color(border())
        .rounded(px(RADIUS_MD))
        .tw_text_xs()
        .when(!enabled, |button| button.opacity(0.5))
        .hover_now(move |button| {
            if enabled {
                button.bg(rgb(SURFACE_RAISED))
            } else {
                button
            }
        })
        .when(enabled, |button| button.cursor_pointer())
}

fn repo_tabs(session: &SessionInfo, selected: Option<&str>, cx: &Context<Root>) -> Stateful<Div> {
    div()
        .id("graph-repos")
        .flex_none()
        .flex()
        .gap_1()
        .overflow_x_scroll()
        .border_b_1()
        .border_color(border())
        .px_4()
        .children(session.repos.iter().enumerate().map(|(index, repo)| {
            let path = repo.path.clone();
            let active = selected == Some(path.as_str());
            div()
                .id(("graph-repo", index))
                .flex_none()
                .px_3()
                .py_2()
                .border_b_2()
                .border_color(rgb(if active { FOREGROUND } else { BACKGROUND }))
                .tw_text_sm()
                .text_color(rgb(if active { FOREGROUND } else { MUTED_FG }))
                .cursor_pointer()
                .hover_now(|button| button.text_color(rgb(FOREGROUND)))
                .child(path.clone())
                // As gasho-web's: another repository replaces the place.
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.replacing(cx, |this, cx| this.open_graph(Some(path.clone()), cx))
                }))
        }))
}

fn summary(graph: &GitGraph) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .tw_text_xs()
        .text_color(rgb(MUTED_FG))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(icon("git-branch", 14., rgb(MUTED_FG)))
                .child(
                    graph
                        .head
                        .clone()
                        .unwrap_or_else(|| "特定のブランチを指していません（detached HEAD）".into()),
                ),
        )
        .when_some(graph.changes.as_ref(), |summary, changes| {
            summary.child(changes_label(changes))
        })
}

fn changes_label(changes: &GitChanges) -> String {
    let counts = [
        ("ステージ済み", changes.staged),
        ("未ステージ", changes.unstaged),
        ("未追跡", changes.untracked),
    ];
    let parts: Vec<_> = counts
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(label, count)| format!("{label} {count}"))
        .collect();
    if parts.is_empty() {
        "未コミットの変更なし".into()
    } else {
        format!("未コミットの変更：{}", parts.join("・"))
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
    branches.sort_by(|a, b| {
        (a.remote, head != Some(a.name.as_str()), &a.name).cmp(&(b.remote, head != Some(b.name.as_str()), &b.name))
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
                .cursor_pointer()
                .child(anim::chevron(
                    "graph-branches-chevron",
                    Turn::Quarter,
                    open,
                    14.,
                    rgb(MUTED_FG),
                    Tween::TRANSITION,
                ))
                .child(format!("ブランチ（{}）", branches.len()))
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
    let color = if head {
        LANE_COLORS[1]
    } else if branch.remote {
        LANE_COLORS[0]
    } else {
        MUTED_FG
    };
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .text_size(px(13.))
        .when(index != 0, |row| row.border_t_1().border_color(border()))
        .when(head, |row| row.bg(rgb(HEAD_BACKGROUND)))
        .child(div().flex_none().child(icon(
            if branch.remote { "cloud" } else { "git-branch" },
            14.,
            rgb(color),
        )))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_color(rgb(color))
                .child(mono_text(branch.name.clone())),
        )
        .when(head, |row| row.child(badge("チェックアウト中".into(), "local", false)))
        .when(!branch.remote, |row| row.child(upstream_state(branch)))
        .when_some(url, |row, url| {
            row.child(
                div()
                    .id(("graph-branch-link", index))
                    .flex_none()
                    .cursor_pointer()
                    .rounded(px(RADIUS_MD))
                    .hover_now(|button| button.bg(rgb(SURFACE_RAISED)))
                    .child(icon("external-link", 14., rgb(MUTED_FG)))
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            )
        })
}

fn upstream_state(branch: &GitBranch) -> Div {
    let state = div()
        .flex_none()
        .flex()
        .gap_2()
        .tw_text_xs()
        .tabular_nums()
        .text_color(rgb(MUTED_FG));
    let ahead = branch.ahead.unwrap_or(0);
    let behind = branch.behind.unwrap_or(0);
    if branch.upstream_gone {
        state.child("上流は削除済み")
    } else if branch.upstream.is_none() {
        state.child("上流なし")
    } else if ahead == 0 && behind == 0 {
        state.child("同期済み")
    } else {
        state
            .when(ahead > 0, |state| {
                state.child(div().text_color(rgb(LANE_COLORS[3])).child(format!("↑{ahead}")))
            })
            .when(behind > 0, |state| {
                state.child(div().text_color(rgb(LANE_COLORS[0])).child(format!("↓{behind}")))
            })
    }
}

fn has_columns(panel_width: f32) -> bool {
    panel_width - BODY_PADDING * 2. >= COLUMNS_MIN_WIDTH
}

fn commits(graph: &GitGraph, columns: bool, cx: &Context<Root>) -> Div {
    let section = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().tw_text_sm().child("コミット"));
    if graph.commits.is_empty() {
        return section.child(status("コミットはまだありません。", MUTED_FG));
    }
    section
        .child(list().py_1().child(lazy_rows(
            graph.commits.len(),
            cx.processor(move |root: &mut Root, rows: Range<usize>, _, _| {
                root.graph
                    .shown
                    .as_ref()
                    .map_or_else(Vec::new, |shown| commit_rows(shown, rows, columns))
            }),
        )))
        .when(graph.truncated, |section| {
            section.child(
                div()
                    .tw_text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child(format!("新しいものから {} 件を表示しています。", graph.commits.len())),
            )
        })
}

fn commit_rows(shown: &Shown, rows: Range<usize>, columns: bool) -> Vec<AnyElement> {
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
    columns: bool,
    subject: &ScrollHandle,
) -> Div {
    let head = graph.head_hash.as_deref() == Some(commit.hash.as_str());
    let author = || {
        div()
            .flex_none()
            .whitespace_nowrap()
            .tw_text_xs()
            .text_color(rgb(MUTED_FG))
            .child(commit.author.clone())
    };
    div()
        .flex()
        .items_center()
        .h(px(ROW_HEIGHT))
        .pr_3()
        .gap_1()
        .text_size(px(13.))
        .when(head, |row| row.bg(rgb(HEAD_BACKGROUND)))
        .child(lanes(row, lane_count, head))
        .child(
            // A flex row, so the line keeps its whole width: GPUI scrolls only as far as the direct child reaches.
            div()
                .id(("graph-subject", index))
                .flex()
                .flex_1()
                .min_w_0()
                .overflow_x_scroll()
                .track_scroll(subject)
                .map(|mut subject| {
                    // The wheel scrolls the list, not this row sideways, as Web's `overflow-x-auto`.
                    subject.style().restrict_scroll_to_axis = Some(true);
                    subject
                })
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .pr_4()
                        .children(refs(commit, head, graph.head.as_deref(), upstreams))
                        .child(div().flex_none().whitespace_nowrap().child(commit.subject.clone()))
                        .when(!columns, |line| {
                            line.child(author().pl_2()).child(short_hash(graph, commit, index))
                        }),
                ),
        )
        .when(columns, |line| {
            line.child(author().w(px(AUTHOR_WIDTH)).pl_3().truncate())
        })
        .child(
            div()
                .w(px(64.))
                .flex_none()
                .whitespace_nowrap()
                .text_right()
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child(relative_time(commit.at, now)),
        )
        .when(columns, |line| {
            line.child(short_hash(graph, commit, index).w(px(62.)).text_right())
        })
}

fn short_hash(graph: &GitGraph, commit: &GitCommit, index: usize) -> Hovered<Stateful<Div>> {
    let url = github_url(graph).map(|url| format!("{url}/commit/{}", encode_uri_component(&commit.hash)));
    let short: String = commit.hash.chars().take(7).collect();
    div()
        .id(("graph-commit-link", index))
        .flex_none()
        .whitespace_nowrap()
        .tw_text_xs()
        .text_color(rgb(MUTED_FG))
        .font_family(MONO)
        .child(short)
        .hover_now({
            let opens = url.is_some();
            move |hash| if opens { hash.text_color(rgb(FOREGROUND)) } else { hash }
        })
        .when_some(url, |hash, url| {
            hash.cursor_pointer().on_click(move |_, _, cx| cx.open_url(&url))
        })
}

fn refs(commit: &GitCommit, head: bool, head_branch: Option<&str>, upstreams: &HashMap<&str, &str>) -> Vec<Div> {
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
        badges.push(badge("HEAD".into(), "head", false));
    }
    badges.extend(refs.into_iter().map(|reference| {
        let on_remote = reference.kind == "local"
            && upstreams
                .get(reference.name.as_str())
                .is_some_and(|upstream| synced.contains(upstream));
        badge(
            reference.name.clone(),
            tone(&reference.kind, &reference.name),
            on_remote,
        )
    }));
    badges
}

fn badge(label: String, tone: &str, on_remote: bool) -> Div {
    let color = match tone {
        "head" => EMERALD,
        "local" => LANE_COLORS[1],
        "remote" => SKY,
        _ => LANE_COLORS[3],
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(soft(color))
        .bg(soft(color))
        .text_size(px(11.))
        .text_color(rgb(color))
        .when(tone == "head", |pill| {
            pill.bg(rgb(EMERALD)).text_color(rgb(EMERALD_950))
        })
        .when(tone == "tag", |pill| pill.child(icon("tag", 12., rgb(color))))
        .child(div().whitespace_nowrap().font_family(MONO).child(mono_text(label)))
        .when(on_remote, |pill| pill.child(icon("cloud", 12., rgb(color))))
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
            let color = LANE_COLORS[row.color];
            let background = if head { HEAD_BACKGROUND } else { BACKGROUND };
            if head {
                let outer = Bounds::new(center - point(px(8.), px(8.)), size(px(16.), px(16.)));
                window.paint_quad(gpui::quad(
                    outer,
                    px(8.),
                    gpui::transparent_black(),
                    px(1.5),
                    rgb(color),
                    gpui::BorderStyle::default(),
                ));
            }
            let radius = px(if head { 5. } else { 4. });
            draw_dot(window, center, radius, color);
            if row.merge {
                draw_dot(window, center, radius - px(2.), background);
            }
        },
    )
    .w(px(LANE_PAD * 2. + LANE_WIDTH * lane_count as f32))
    .h(px(ROW_HEIGHT))
    .flex_none()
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
        window.paint_path(path, rgb(LANE_COLORS[color]));
    }
}

fn draw_dot(window: &mut Window, center: Point<Pixels>, radius: Pixels, color: u32) {
    let bounds = Bounds::new(center - point(radius, radius), size(radius * 2., radius * 2.));
    window.paint_quad(fill(bounds, rgb(color)).corner_radii(radius));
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

    #[test]
    fn only_the_commits_asked_for_are_made() {
        let mut panel = GraphPanel::default();
        panel.show(graph(vec![commit("c", &["b"]), commit("b", &["a"]), commit("a", &[])]));
        let shown = panel.shown.as_ref().unwrap();
        assert_eq!(commit_rows(shown, 1..3, true).len(), 2);
        assert!(commit_rows(shown, 3..3, false).is_empty());
    }

    #[test]
    fn author_and_short_id_get_columns_from_web_md_width() {
        assert!(!has_columns(380.));
        assert!(!has_columns(COLUMNS_MIN_WIDTH + BODY_PADDING * 2. - 1.));
        assert!(has_columns(COLUMNS_MIN_WIDTH + BODY_PADDING * 2.));
        assert!(has_columns(620.));
    }
}
