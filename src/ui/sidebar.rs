//! The left pane, as gasho-web's sidebar: the logo, the pages, the worktrees of all working servers (nested under the
//! worktree they were started from, narrowed to some repositories), and the button that folds it to its icons.

use gasho_gpui::worktree::grouping::{Group, Grouping};
use gasho_gpui::worktree::{Row, WorktreeEntry, WorktreeStatus};
use gpui::{
    AnyElement, Context, CursorStyle, FontWeight, MouseButton, SharedString, Window, deferred, div, prelude::*, px,
    rgb, rgba,
};

use super::dialogs::Menu;
use super::icons::icon;
use super::theme::{
    AMBER, EMERALD, FOREGROUND, NEUTRAL_DOT, RADIUS_MD, RADIUS_SM, SECONDARY, SIDEBAR_BG, SIDEBAR_BORDER, SUBTLE_FG,
    dot, kbd, shortcut,
};
use super::{Live, Root, Route, SidebarState};

pub const WIDTH: f32 = 248.;
pub const MIN_WIDTH: f32 = 200.;
pub const MAX_WIDTH: f32 = 360.;
pub const COLLAPSED: f32 = 56.;

/// neutral-400: the text of a row that is not the open one.
const ROW_TEXT: u32 = 0xa3a3a3;
/// neutral-900: the ground of a row under the mouse.
const ROW_HOVER: u32 = 0x171717;

/// What a dragged row of the list carries: dropped on a sibling, it takes that one's place.
#[derive(Clone)]
struct DraggedWorktree {
    key: String,
    /// The key of the worktree it is nested under, if any: it goes among its siblings only.
    parent: Option<String>,
    title: SharedString,
}

/// What follows the pointer while a row is dragged.
struct DragGhost(SharedString);

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_1()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(rgb(SIDEBAR_BORDER))
            .bg(rgb(SECONDARY))
            .text_sm()
            .text_color(rgb(FOREGROUND))
            .child(self.0.clone())
    }
}

/// What the list shows, worked out once for the render and the keys that move through it.
pub struct List<'a> {
    pub entries: &'a [WorktreeEntry],
    pub rows: &'a [Row],
    pub groups: &'a [Group],
    /// The key of the worktree open on the right.
    pub open: Option<&'a str>,
    /// The repositories it can be narrowed to.
    pub repos: &'a [String],
}

pub fn render(
    live: &Live,
    state: &SidebarState,
    list: List,
    accounts_open: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let collapsed = state.collapsed;
    let width = if collapsed { COLLAPSED } else { state.width };
    let header = div()
        .h(px(56.))
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px(px(18.))
        .child(div().text_base().child("🙏"))
        .when(!collapsed, |b| {
            b.child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Gasho"))
        });
    let unread = live.machines.unread();
    let page = |id: &'static str, label: &'static str, name: &'static str, route: Route, badge: Option<String>| {
        let active = route_page(&live.route) == Some(id);
        nav_row(SharedString::from(format!("nav-{id}")), active, collapsed)
            .child(slot(icon(name, 18., rgb(if active { FOREGROUND } else { ROW_TEXT }))))
            .when(!collapsed, |b| {
                b.child(div().flex_1().min_w_0().truncate().child(label))
                    .when_some(badge, |b, badge| b.child(count(badge)))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.go(route.clone(), cx)))
    };
    let pages = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_2()
        .pt_2()
        .child(page(
            "home",
            "ホーム",
            "home",
            Route::Home,
            (unread > 0).then(|| unread.to_string()),
        ))
        .child(page("devices", "端末", "key-round", Route::Devices, None))
        .child(page(
            "plugins",
            "プラグイン",
            "puzzle",
            Route::Plugins,
            Some(super::plugins::update_count(live))
                .filter(|n| *n > 0)
                .map(|n| n.to_string()),
        ))
        .child(page("settings", "設定", "settings", Route::Settings, None));
    let heading = if collapsed {
        div()
            .mx(px(10.))
            .my_2()
            .h(px(1.))
            .bg(rgb(SIDEBAR_BORDER))
            .into_any_element()
    } else {
        let title = if state.repos.is_empty() {
            "worktree".to_owned()
        } else {
            let mut picked: Vec<&String> = state.repos.iter().collect();
            picked.sort();
            format!(
                "worktree · {}",
                picked.iter().map(|r| r.as_str()).collect::<Vec<_>>().join("、")
            )
        };
        div()
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .pt_4()
            .pb_1()
            .pl(px(18.))
            .pr(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(rgb(SUBTLE_FG))
                    .child(title),
            )
            .child(
                section_button(
                    "repo-filter",
                    "list-filter",
                    state.filter_open || !state.repos.is_empty(),
                )
                .on_click(cx.listener(|this, _, _, cx| this.toggle_filter(cx))),
            )
            .child(
                section_button("repo-clone", "book-open", false)
                    .on_click(cx.listener(|this, _, window, cx| this.open_clone(window, cx))),
            )
            .child(
                section_button("launch", "plus", false)
                    .on_click(cx.listener(|this, _, _, cx| this.new_session(None, cx))),
            )
            .when(state.filter_open, |b| b.child(render_filter(state, list.repos, cx)))
            .into_any_element()
    };
    let several = live.machines.list.len() > 1;
    let flat = state.grouping == Grouping::Flat;
    let row = |row: &Row| render_row(&list, row, collapsed, several, state.grouping, cx);
    let rows =
        div()
            .id("worktrees")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px_2()
            .pt(px(2.))
            .pb_2()
            .when(list.entries.is_empty() && !collapsed, |b| {
                b.child(div().px(px(10.)).py_2().text_xs().text_color(rgb(SUBTLE_FG)).child(
                    if !live.machines.received {
                        "一覧を待っています…"
                    } else if !state.repos.is_empty() {
                        "絞り込んだリポジトリに worktree はありません"
                    } else {
                        "worktree はまだありません"
                    },
                ))
            })
            .children(list.rows.iter().map(row))
            .when(!flat, |b| {
                b.children(list.groups.iter().map(|group| {
                    let id = group.id.clone();
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .when(!collapsed, |b| {
                            b.child(
                                nav_row(SharedString::from(format!("group-{id}")), false, false)
                                    .py_1()
                                    .gap_2()
                                    .text_xs()
                                    .child(icon(
                                        if group.folded { "chevron-right" } else { "chevron-down" },
                                        12.,
                                        rgb(SUBTLE_FG),
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(div().truncate().child(group.title.clone()))
                                            .when(!group.description.is_empty(), |b| {
                                                b.child(
                                                    div()
                                                        .truncate()
                                                        .text_color(rgb(SUBTLE_FG))
                                                        .child(group.description.clone()),
                                                )
                                            }),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold_group(&id, cx))),
                            )
                        })
                        .children(group.rows.iter().map(row))
                }))
            });
    let footer = div()
        .flex_none()
        .border_t_1()
        .border_color(rgb(SIDEBAR_BORDER))
        .p_2()
        .child(
            nav_row("sidebar-accounts", accounts_open, collapsed)
                .child(slot(
                    div()
                        .relative()
                        .child(icon("circle-user-round", 18., rgb(ROW_TEXT)))
                        .when(super::accounts::needs_login(&live.machines.list), |b| {
                            b.child(div().absolute().top(px(-2.)).right(px(-2.)).child(dot(AMBER)))
                        }),
                ))
                .when(!collapsed, |b| b.child("アカウント"))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_accounts(cx))),
        )
        .child(
            nav_row("fold", false, collapsed)
                .child(slot(icon("panel-left", 18., rgb(ROW_TEXT))))
                .when(!collapsed, |b| {
                    b.child(div().flex_1().child("畳む")).child(kbd(shortcut("B")))
                })
                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
        );
    div()
        .relative()
        .w(px(width))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .overflow_hidden()
        .border_r_1()
        .border_color(rgb(SIDEBAR_BORDER))
        .bg(rgb(SIDEBAR_BG))
        .text_sm()
        .child(header)
        .child(pages)
        .child(heading)
        .child(rows)
        .child(footer)
        .when(!collapsed, |b| {
            b.child(
                div()
                    .id("sidebar-resize")
                    .absolute()
                    .top_0()
                    .right_0()
                    .h_full()
                    .w(px(6.))
                    .cursor(CursorStyle::ResizeLeftRight)
                    .hover(|b| b.bg(rgba(0xffffff14)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            this.start_resize(event.click_count, cx);
                            cx.stop_propagation();
                        }),
                    ),
            )
        })
}

/// Which page of the sidebar a route is, if one.
fn route_page(route: &Route) -> Option<&'static str> {
    match route {
        Route::Home => Some("home"),
        Route::Devices => Some("devices"),
        Route::Plugins => Some("plugins"),
        Route::Settings => Some("settings"),
        Route::Session { .. } | Route::Worktree { .. } => None,
        #[cfg(feature = "just-chat")]
        Route::JustChat => None,
    }
}

/// A row of the sidebar: 36 high, its icon in a 20 square, the open one on a ground of its own.
fn nav_row(id: impl Into<gpui::ElementId>, active: bool, collapsed: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .min_h(px(36.))
        .flex()
        .items_center()
        .gap_3()
        .px(px(10.))
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .when(collapsed, |b| b.justify_center().px_0())
        .text_color(rgb(if active { FOREGROUND } else { ROW_TEXT }))
        .when(active, |b| b.bg(rgb(SECONDARY)))
        .when(!active, |b| {
            b.hover(|b| b.bg(rgb(ROW_HOVER)).text_color(rgb(FOREGROUND)))
        })
}

fn slot(child: impl IntoElement) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .child(child)
}

fn count(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(RADIUS_SM))
        .bg(rgb(SECONDARY))
        .text_size(px(11.))
        .text_color(rgb(0xd4d4d4))
        .child(label.into())
}

/// A button at the right of the list's title.
fn section_button(id: &'static str, name: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_SM))
        .cursor_pointer()
        .when(on, |b| b.bg(rgb(SECONDARY)))
        .hover(|b| b.bg(rgb(SECONDARY)))
        .child(icon(name, 16., rgb(if on { FOREGROUND } else { SUBTLE_FG })))
}

pub fn status_color(status: WorktreeStatus) -> u32 {
    match status {
        WorktreeStatus::Waiting | WorktreeStatus::Busy => AMBER,
        WorktreeStatus::Idle => EMERALD,
        WorktreeStatus::Unknown | WorktreeStatus::None => NEUTRAL_DOT,
    }
}

fn render_row(
    list: &List,
    row: &Row,
    collapsed: bool,
    several: bool,
    grouping: Grouping,
    cx: &Context<Root>,
) -> AnyElement {
    let entry = &list.entries[row.index];
    let open = list.open == Some(entry.key.as_str());
    let description = (grouping != Grouping::Repo)
        .then(|| {
            [entry.repo.clone(), several.then(|| entry.machine_name.clone())]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .filter(|description| !description.is_empty());
    let badge = if !entry.connected {
        Some("オフライン")
    } else if entry.waits() || row.hidden_waiting {
        Some("確認")
    } else {
        None
    };
    let key = entry.key.clone();
    let menu_key = key.clone();
    let id = SharedString::from(format!("worktree-{}", entry.key));
    let button = nav_row(id, open, collapsed)
        .py_1()
        .when(grouping == Grouping::Flat, |b| {
            let parent = row.under.map(|i| list.entries[i].key.clone());
            let dragged = DraggedWorktree {
                key: entry.key.clone(),
                parent: parent.clone(),
                title: entry.title().to_owned().into(),
            };
            let (target, over) = (entry.key.clone(), (entry.key.clone(), parent));
            b.on_drag(dragged, |dragged, _, _, cx| {
                cx.new(|_| DragGhost(dragged.title.clone()))
            })
            .drag_over::<DraggedWorktree>(move |style, dragged, _, _| {
                if dragged.key != over.0 && dragged.parent == over.1 {
                    style.bg(rgb(SECONDARY))
                } else {
                    style
                }
            })
            .on_drop::<DraggedWorktree>(cx.listener(move |this, dragged: &DraggedWorktree, _, cx| {
                this.move_worktree_to(&dragged.key, &target, cx)
            }))
        })
        .child(slot(dot(status_color(entry.status()))))
        .when(!collapsed, |b| {
            b.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(entry.title().to_owned()))
                    .when_some(description, |b, description| {
                        b.child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(rgb(SUBTLE_FG))
                                .child(description),
                        )
                    }),
            )
            .when_some(badge, |b, badge| b.child(count(badge)))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.open_worktree(&key, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                this.open_menu(Menu::Worktree(menu_key.clone()), event.position, cx);
            }),
        );
    if collapsed {
        return button.into_any_element();
    }
    let fold = row.parent.then(|| {
        let key = entry.key.clone();
        div()
            .id(SharedString::from(format!("fold-{}", entry.key)))
            .absolute()
            .left(px(-4.))
            .top_0()
            .bottom_0()
            .w(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(icon(
                if row.folded { "chevron-right" } else { "chevron-down" },
                12.,
                rgb(SUBTLE_FG),
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_fold_worktree(&key, cx);
                cx.stop_propagation();
            }))
    });
    // A nested row is one step in, with the line that joins it to its parent at its left.
    div()
        .relative()
        .when(row.depth > 0, |b| {
            b.ml(px(19. + 20. * (row.depth - 1) as f32))
                .pl_1()
                .border_l_1()
                .border_color(rgb(SIDEBAR_BORDER))
        })
        .child(button)
        .children(fold)
        .into_any_element()
}

/// The menu for grouping and narrowing the list.
fn render_filter(state: &SidebarState, repos: &[String], cx: &Context<Root>) -> impl IntoElement + use<> {
    let item = |id: SharedString, label: String, mark: Option<(&'static str, u32)>| {
        div()
            .id(id)
            .h(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .rounded(px(RADIUS_SM))
            .cursor_pointer()
            .hover(|b| b.bg(rgb(SECONDARY)))
            .child(
                div()
                    .size(px(16.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when_some(mark, |b, (name, color)| b.child(icon(name, 14., rgb(color)))),
            )
            .child(div().flex_1().min_w_0().truncate().child(label))
    };
    let check = |checked: bool| checked.then_some(("check", FOREGROUND));
    deferred(
        div()
            .id("repo-filter-menu")
            .occlude()
            .absolute()
            .top(px(40.))
            .right(px(8.))
            .w(px((state.width - 16.).min(224.)))
            .max_h(px(320.))
            .overflow_y_scroll()
            .p_1()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(rgb(SIDEBAR_BORDER))
            .bg(rgb(super::theme::POPOVER))
            .shadow_lg()
            .text_sm()
            .text_color(rgb(FOREGROUND))
            .child(
                div()
                    .px_2()
                    .py_1()
                    .text_xs()
                    .text_color(rgb(SUBTLE_FG))
                    .child("worktree の分け方"),
            )
            .children(
                [
                    (Grouping::Flat, "group-flat", "分けない"),
                    (Grouping::Repo, "group-repo", "リポジトリ別"),
                    (Grouping::Status, "group-status", "作業状態別"),
                ]
                .into_iter()
                .map(|(grouping, id, label)| {
                    item(id.into(), label.into(), check(state.grouping == grouping))
                        .on_click(cx.listener(move |this, _, _, cx| this.pick_grouping(grouping, cx)))
                }),
            )
            .child(div().flex_none().mx_1().my_1().h(px(1.)).bg(rgb(SIDEBAR_BORDER)))
            .child(
                div()
                    .px_2()
                    .py_1()
                    .text_xs()
                    .text_color(rgb(SUBTLE_FG))
                    .child("リポジトリで絞り込む"),
            )
            .child(
                item("repo-all".into(), "すべて".into(), check(state.repos.is_empty()))
                    .on_click(cx.listener(|this, _, _, cx| this.pick_repo(None, cx))),
            )
            .when(repos.is_empty(), |b| {
                b.child(
                    div()
                        .px_2()
                        .py_1()
                        .text_xs()
                        .text_color(rgb(SUBTLE_FG))
                        .child("リポジトリの worktree はありません"),
                )
            })
            .children(repos.iter().map(|repo| {
                let picked = repo.clone();
                item(
                    SharedString::from(format!("repo-{repo}")),
                    repo.clone(),
                    check(state.repos.contains(repo)),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.pick_repo(Some(&picked), cx)))
            }))
            .child(div().flex_none().mx_1().my_1().h(px(1.)).bg(rgb(SIDEBAR_BORDER)))
            .child(
                item(
                    "repo-manage".into(),
                    "リポジトリを登録・解除…".into(),
                    Some(("folder-git-2", SUBTLE_FG)),
                )
                .on_click(cx.listener(|this, _, window, cx| this.open_repos(window, cx))),
            ),
    )
    .with_priority(1)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use gasho_gpui::config;
    use gasho_gpui::state::MachineInfo;
    use gasho_gpui::worktree;
    use gpui::{Keystroke, MouseMoveEvent, point};

    use super::super::tests::root_for_test;
    use super::super::{Screen, WorktreeKey, worktree_key};
    use super::*;

    /// A `gpui.json` of the test's own under the system's temporary folder, holding `json`: the user's own file is
    /// never touched, and the tests running at once each write their own.
    fn config_file(json: &serde_json::Value) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "gasho-gpui-sidebar-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gpui.json");
        std::fs::write(&path, serde_json::to_vec(json).unwrap()).unwrap();
        path
    }

    fn paired() -> serde_json::Value {
        serde_json::json!({
            "server": "http://127.0.0.1:7742",
            "deviceId": "dev",
            "token": "tok",
            "name": "test",
        })
    }

    /// The `sidebar` of the file as written, `null` when it is not.
    fn written(path: &Path) -> serde_json::Value {
        let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        json.get("sidebar").cloned().unwrap_or_default()
    }

    fn saved(path: &Path) -> config::Sidebar {
        config::load(path).unwrap().unwrap().sidebar
    }

    /// The working server m1 with the worktrees /a, /b and /c (used last first), a session in each: sa, sb and sc.
    fn machines() -> Vec<MachineInfo> {
        vec![
            serde_json::from_value(serde_json::json!({
                "id": "m1",
                "name": "box",
                "connected": true,
                "sessions": [
                    {"sessionId": "sa", "cwd": "/a", "status": "idle", "lastActivityAt": 300.0, "github": {"owner": "o", "name": "ra"}},
                    {"sessionId": "sb", "cwd": "/b", "status": "idle", "lastActivityAt": 200.0, "github": {"owner": "o", "name": "rb"}},
                    {"sessionId": "sc", "cwd": "/c", "status": "idle", "lastActivityAt": 100.0, "github": {"owner": "o", "name": "rb"}}
                ]
            }))
            .unwrap(),
        ]
    }

    /// A root with the session sb of m1 open, keeping its state in a `gpui.json` of its own, which holds `json`.
    fn saving_root(json: &serde_json::Value, cx: &mut Context<Root>) -> (Root, PathBuf) {
        let path = config_file(json);
        let mut root = root_for_test("m1", "sb", cx);
        root.path = Ok(path.clone());
        if let Screen::Connected(live) = &mut root.screen {
            live.machines.list = machines();
        }
        (root, path)
    }

    fn order(root: &Root) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.arranged(live).into_iter().map(|e| e.path).collect()
    }

    #[test]
    fn the_sidebar_opens_as_it_was_left_with_its_width_within_bounds() {
        gpui::Application::headless().run(|cx| {
            let cases = [
                (Some(50), MIN_WIDTH),
                (Some(1000), MAX_WIDTH),
                (Some(MIN_WIDTH as u16 - 1), MIN_WIDTH),
                (Some(MAX_WIDTH as u16 + 1), MAX_WIDTH),
                (Some(300), 300.),
                (None, WIDTH),
            ];
            for (width, opened) in cases {
                let mut json = paired();
                json["sidebar"] = serde_json::json!({
                    "collapsed": true,
                    "width": width,
                    "repos": ["ra"],
                    "order": ["k2", "k1"],
                    "folded": ["k1"],
                    "lastOpened": {"k1": "s1"},
                    "selected": "k1",
                });
                let path = config_file(&json);
                let kept = config::load(&path).unwrap().unwrap().sidebar;
                let root = cx.new(|cx| root_for_test("m1", "s0", cx));
                root.update(cx, |root, _| {
                    root.restore_sidebar(kept);
                    assert_eq!(root.sidebar.width, opened, "{width:?}");
                    assert!(root.sidebar.collapsed);
                    assert_eq!(root.sidebar.repos, ["ra".to_owned()].into());
                    assert_eq!(root.sidebar.order, ["k2", "k1"]);
                    assert_eq!(root.sidebar.folded, ["k1".to_owned()].into());
                    assert_eq!(root.last_opened.get("k1").map(String::as_str), Some("s1"));
                    assert_eq!(root.selected.as_deref(), Some("k1"));
                });
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn a_file_without_the_sidebar_opens_it_as_new() {
        gpui::Application::headless().run(|cx| {
            let path = config_file(&paired());
            let kept = config::load(&path).unwrap().unwrap().sidebar;
            let root = cx.new(|cx| root_for_test("m1", "s0", cx));
            root.update(cx, |root, _| {
                root.restore_sidebar(kept);
                assert!(!root.sidebar.collapsed);
                assert_eq!(root.sidebar.width, WIDTH);
                assert!(root.sidebar.repos.is_empty() && root.sidebar.folded.is_empty());
                assert!(root.sidebar.order.is_empty());
                assert_eq!(root.sidebar.grouping, Grouping::Repo);
                assert!(root.sidebar.folded_groups.is_empty());
                assert!(root.last_opened.is_empty());
                assert_eq!(root.selected, None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn its_own_width_is_not_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar);
                root.toggle_sidebar(cx);
                assert_eq!(written(&path)["collapsed"], true);
                assert!(written(&path)["width"].is_null());
                assert_eq!(saved(&path).width, None);

                // A width brought within bounds when the app opened is written as it is now.
                let mut json = paired();
                json["sidebar"] = serde_json::json!({"width": 1000});
                let path = config_file(&json);
                root.path = Ok(path.clone());
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar);
                root.toggle_sidebar(cx);
                assert_eq!(saved(&path).width, Some(MAX_WIDTH as u16));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn folding_the_sidebar_is_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.toggle_sidebar(cx);
                assert!(saved(&path).collapsed);
                root.toggle_sidebar(cx);
                assert!(!saved(&path).collapsed);
                assert!(written(&path).is_null(), "a sidebar as new leaves no trace");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn narrowing_the_list_is_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.pick_repo(Some("rb"), cx);
                root.pick_repo(Some("ra"), cx);
                assert_eq!(saved(&path).repos, ["ra", "rb"]);
                root.pick_repo(Some("rb"), cx);
                assert_eq!(saved(&path).repos, ["ra"]);
                root.pick_repo(None, cx);
                assert!(saved(&path).repos.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn folding_a_worktree_is_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let (a, b) = (worktree::key("m1", "/a"), worktree::key("m1", "/b"));
                root.toggle_fold_worktree(&b, cx);
                root.toggle_fold_worktree(&a, cx);
                assert_eq!(saved(&path).folded, [a.clone(), b.clone()]);
                root.toggle_fold_worktree(&b, cx);
                assert_eq!(saved(&path).folded, [a]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn its_width_is_written_once_dragged() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let drag = |x: f32| MouseMoveEvent {
                    position: point(px(x), px(10.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                };
                root.start_resize(1, cx);
                root.resize_to(&drag(300.4), cx);
                // Written when the button is let go, not while it is dragged.
                assert_eq!(saved(&path).width, None);
                root.stop_resize(cx);
                assert_eq!(saved(&path).width, Some(300));

                // Dragged past its bounds, it stops at them.
                root.start_resize(1, cx);
                root.resize_to(&drag(9999.), cx);
                root.stop_resize(cx);
                assert_eq!(saved(&path).width, Some(MAX_WIDTH as u16));

                // Pressed twice, its edge takes it back to its own width, which is not written.
                root.start_resize(2, cx);
                assert_eq!(root.sidebar.width, WIDTH);
                assert_eq!(saved(&path).width, None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn reordering_the_worktrees_is_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let path = root.path.clone().unwrap();
                let (a, c) = (worktree::key("m1", "/a"), worktree::key("m1", "/c"));
                root.move_worktree_to(&c, &a, cx);
                assert_eq!(order(root), ["/c", "/a", "/b"]);
                let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen")
                };
                let machines = live.machines.list.clone();
                root.pick_grouping(Grouping::Repo, cx);
                assert_eq!(root.sidebar_entries(worktree::worktrees(&machines))[0].path, "/a");
                root.pick_grouping(Grouping::Flat, cx);
                assert_eq!(root.sidebar_entries(worktree::worktrees(&machines))[0].path, "/c");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_grouping_and_each_modes_folds_survive_a_restart() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let repo = "m1\u{1f}\u{1f}name\u{1f}ra";
                root.toggle_fold_group(repo, cx);
                root.pick_grouping(Grouping::Status, cx);
                root.toggle_fold_group("idle", cx);
                let kept = saved(&path);
                assert_eq!(kept.grouping, Grouping::Status);
                assert_eq!(kept.folded_groups[&Grouping::Repo], [repo]);
                assert_eq!(kept.folded_groups[&Grouping::Status], ["idle"]);

                root.restore_sidebar(kept);
                assert_eq!(root.sidebar.grouping, Grouping::Status);
                root.toggle_fold_group("idle", cx);
                root.pick_grouping(Grouping::Flat, cx);
                let kept = saved(&path);
                assert_eq!(kept.grouping, Grouping::Flat);
                assert_eq!(kept.folded_groups, [(Grouping::Repo, vec![repo.into()])].into());
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn opening_a_session_is_written() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let c = worktree::key("m1", "/c");
                root.open_session("m1", "sc", cx);
                let kept = saved(&path);
                assert_eq!(kept.last_opened.get(&c).map(String::as_str), Some("sc"));
                assert_eq!(kept.selected.as_deref(), Some(c.as_str()));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn ctrl_alt_shift_up_and_down_move_the_open_worktree() {
        let key = |s: &str| worktree_key(&Keystroke::parse(s).unwrap());
        assert_eq!(key("ctrl-alt-shift-up"), Some(WorktreeKey::Shift(-1)));
        assert_eq!(key("ctrl-alt-shift-down"), Some(WorktreeKey::Shift(1)));
        assert_eq!(key("ctrl-alt-up"), Some(WorktreeKey::Move(-1)));
        assert_eq!(key("ctrl-alt-down"), Some(WorktreeKey::Move(1)));
        for other in [
            "ctrl-shift-up",
            "alt-shift-down",
            "shift-up",
            "up",
            "ctrl-alt-shift-left",
        ] {
            assert_eq!(key(other), None, "{other}");
        }

        gpui::Application::headless().run(move |cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let path = root.path.clone().unwrap();
                let shift = |root: &mut Root, keys: &str, cx: &mut Context<Root>| {
                    let Some(WorktreeKey::Shift(step)) = key(keys) else {
                        panic!("{keys} moves no worktree");
                    };
                    root.shift_worktree(step, cx);
                };
                // sb's worktree /b is open.
                assert_eq!(order(root), ["/a", "/b", "/c"]);
                shift(root, "ctrl-alt-shift-up", cx);
                assert_eq!(order(root), ["/b", "/a", "/c"]);
                // It stops at the ends.
                shift(root, "ctrl-alt-shift-up", cx);
                assert_eq!(order(root), ["/b", "/a", "/c"]);
                shift(root, "ctrl-alt-shift-down", cx);
                shift(root, "ctrl-alt-shift-down", cx);
                assert_eq!(order(root), ["/a", "/c", "/b"]);
                shift(root, "ctrl-alt-shift-down", cx);
                assert_eq!(order(root), ["/a", "/c", "/b"]);
                let keys: Vec<String> = ["/a", "/c", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }
}
