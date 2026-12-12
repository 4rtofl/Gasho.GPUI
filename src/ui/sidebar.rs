//! The left pane, as gasho-web's sidebar: the logo, the pages, the worktrees of all working servers (nested under the
//! worktree they were started from, narrowed to some repositories), and the button that folds it to its icons.

use std::collections::HashSet;

use gasho_gpui::worktree::grouping::{Group, Grouping};
use gasho_gpui::worktree::{Row, WorktreeEntry, WorktreeStatus};
use gpui::{
    AnimationExt, AnyElement, Context, CursorStyle, Div, ElementId, FontWeight, MouseButton, SharedString, Stateful,
    Window, deferred, div, prelude::*, px, rgb, rgba,
};

use gasho_gpui::motion::Tween;

use super::anim::{self, Slots, Turn};
use super::enter;
use super::icons::icon;
use super::session_tabs::Unread;
use super::theme::{
    AMBER, DESTRUCTIVE, EMERALD, FOREGROUND, NEUTRAL_DOT, Ping, RADIUS_MD, RADIUS_SM, SECONDARY, SIDEBAR_BG,
    SIDEBAR_BORDER, SUBTLE_FG, StatusDot, UNKNOWN_DOT, dot, kbd, shortcut, status_dot,
};
use super::{LaunchPlacement, Live, Root, Route, SidebarState};
use motion::{BADGE, Drawn, Motion, Part};

pub(super) mod motion;

pub const WIDTH: f32 = 248.;
pub const MIN_WIDTH: f32 = 200.;
pub const MAX_WIDTH: f32 = 360.;
pub const COLLAPSED: f32 = 56.;
/// A window narrower than this has no sidebar beside the page, as gasho-web below `md`: the top bar opens it over the
/// page. The right panel lies over the conversation below 740 of room, so this leaves it as it is.
pub const NARROW: f32 = 768.;
/// The drawer's width, gasho-web's `w-[17rem]`, at most 85% of the window.
const DRAWER_WIDTH: f32 = 272.;
/// The top bar's height, gasho-web's `h-12`.
const TOP_BAR: f32 = 48.;

/// neutral-400: the text of a row that is not the open one.
const ROW_TEXT: u32 = 0xa3a3a3;
/// neutral-900: the ground of a row under the mouse.
const ROW_HOVER: u32 = 0x171717;
/// White at 4.5% and its ring at 25%: a row selected together with others, as Web marks it.
const SELECTED_BG: u32 = 0xffffff0b;
const SELECTED_RING: u32 = 0xffffff40;
/// `dark:text-amber-400` of a section's notice.
const SECTION_NOTICE: u32 = 0xffb900;

/// What a dragged row of the list carries: dropped on a sibling, it takes that one's place. Under the headings made
/// by hand, a row at the top of its category also goes to another heading, dropped on its rows or on the heading.
#[derive(Clone)]
struct DraggedWorktree {
    key: String,
    /// The key of the worktree it is nested under, if any: it goes among its siblings only.
    parent: Option<String>,
    /// The id of the category it shows in, under the headings made by hand.
    group: Option<String>,
    title: SharedString,
}

impl DraggedWorktree {
    /// Whether it can be dropped in the category `group` (the one of 「手で決めた状態」 a row shows in), on a row nested
    /// under `parent`: among its siblings in its own category, or at the top of another one.
    fn goes_in(&self, group: &str, parent: Option<&str>) -> bool {
        if self.group.as_deref() == Some(group) {
            self.parent.as_deref() == parent
        } else {
            self.parent.is_none() && parent.is_none()
        }
    }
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
    /// The grouping shown: the one picked, or none while it cannot be used ([`Root::shown_grouping`]).
    pub grouping: Grouping,
    /// Whether gasho-hub keeps the headings made by hand, so that 「手で決めた状態」 can be picked.
    pub manual_offered: bool,
    /// The key of the worktree open on the right.
    pub open: Option<&'a str>,
    /// The repositories it can be narrowed to.
    pub repos: &'a [String],
    /// The worktrees selected together, by key.
    pub selection: &'a HashSet<String>,
}

pub fn is_narrow(window_width: f32) -> bool {
    window_width < NARROW
}

pub fn drawer_width(window_width: f32) -> f32 {
    DRAWER_WIDTH.min(window_width * 0.85)
}

/// Where the sidebar is drawn, which says where its parts that go on moving are laid out.
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// Beside the page, in [`Root`]: they are laid out `over` [`Root`]'s layer.
    Beside { over: &'a Slots },
    /// Opened over the page, `width` wide, unfolded and without the edge to drag, in a view of its own: they move
    /// where they are, or are laid out `over` that view's layer.
    Drawer { width: f32, over: Option<&'a Slots> },
}

impl<'a> Place<'a> {
    fn drawer(self) -> Option<f32> {
        match self {
            Self::Beside { .. } => None,
            Self::Drawer { width, .. } => Some(width),
        }
    }

    fn over(self) -> Option<&'a Slots> {
        match self {
            Self::Beside { over } => Some(over),
            Self::Drawer { over, .. } => over,
        }
    }
}

/// A group's or a nest's chevron turning as it folds and unfolds (`transition-transform duration-200`).
fn fold_chevron(folded: bool) -> impl IntoElement {
    anim::chevron(
        "chevron",
        Turn::Quarter,
        !folded,
        12.,
        rgb(SUBTLE_FG),
        Tween::TRANSITION.lasting(200),
    )
}

/// How the rows of the list are drawn in this frame.
#[derive(Clone, Copy)]
struct Look<'a> {
    collapsed: bool,
    /// The labels' opacity: they fade out as the sidebar folds, and in as it unfolds.
    labels: f32,
    motion: &'a Motion,
    /// The layer the rows' parts that go on moving are laid out over, if any ([`Place::over`]).
    over: Option<&'a Slots>,
}

impl Look<'_> {
    /// Whether the rows have their labels: unfolded, or folded while the labels fade out.
    fn labelled(self) -> bool {
        !self.collapsed || self.labels > 0.
    }
}

/// The logo, and the list: the pages, the worktrees' title, and the worktrees.
fn render_list(
    live: &Live,
    state: &SidebarState,
    list: List,
    look: Look,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let Look {
        collapsed,
        labels,
        motion,
        ..
    } = look;
    let labelled = look.labelled();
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
        item_row(SharedString::from(format!("nav-{id}")), Part::Fixed, active, motion, cx)
            .child(slot(icon(name, 18., rgb(if active { FOREGROUND } else { ROW_TEXT }))))
            .when(labelled, |b| {
                b.child(div().flex_1().min_w_0().truncate().opacity(labels).child(label))
            })
            .when(!collapsed, |b| b.when_some(badge, |b, badge| b.child(count(badge))))
            .on_click(cx.listener(move |this, _, _, cx| this.pick_page(route.clone(), cx)))
    };
    let pages = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_2()
        .pt_2()
        .child(motion.marks(Part::Fixed))
        .child(page(
            "home",
            "ホーム",
            "home",
            Route::Home,
            (unread > 0).then(|| unread.to_string()),
        ));
    #[cfg(feature = "just-chat")]
    let pages = pages.when(live.has_chat(), |b| {
        let active = route_page(&live.route) == Some("chat");
        b.child(
            item_row("nav-chat", Part::Fixed, active, motion, cx)
                .child(slot(icon(
                    "message-circle",
                    18.,
                    rgb(if active { FOREGROUND } else { ROW_TEXT }),
                )))
                .when(labelled, |b| {
                    b.child(div().flex_1().min_w_0().truncate().opacity(labels).child("Chat"))
                })
                .on_click(cx.listener(|this, _, _, cx| this.open_chat(cx))),
        )
    });
    let pages = pages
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
        .when(live.machines.beta_features().is_some(), |b| {
            b.child(page("beta", "Beta 機能", "flask-conical", Route::Beta, None))
        })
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
                section_button("repo-clone", "book-open", false).on_click(cx.listener(|this, _, window, cx| {
                    this.close_drawer(cx);
                    this.open_clone(window, cx);
                })),
            )
            .child(
                section_button("launch", "plus", false).on_click(cx.listener(|this, _, _, cx| {
                    this.close_drawer(cx);
                    this.new_session(LaunchPlacement::Modal, cx);
                })),
            )
            .when(state.filter_open, |b| {
                b.child(render_filter(state, list.repos, list.manual_offered, cx))
            })
            .into_any_element()
    };
    let several = live.machines.list.len() > 1;
    let flat = list.grouping == Grouping::Flat;
    // gasho-web's section notice (`sidebar.tsx`), only while the worktrees are grouped.
    let notice = state
        .move_error
        .as_ref()
        .filter(|_| !collapsed && !flat)
        .map(|(text, _)| {
            div()
                .px(px(18.))
                .pb_1()
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(rgb(SECTION_NOTICE))
                .debug_selector(|| "move-error".into())
                .child(text.clone())
        });
    let manual = list.grouping == Grouping::Manual;
    let unread = Unread::of(&live.machines);
    let row = |row: &Row, group: Option<&str>| render_row(&list, row, group, look, several, &unread, cx);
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
            .child(motion.marks(Part::List))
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
            .children(list.rows.iter().map(|r| row(r, None)))
            .when(!flat, |b| {
                b.children(list.groups.iter().map(|group| {
                    let id = group.id.clone();
                    let (over, target) = (id.clone(), id.clone());
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .when(!collapsed, |b| {
                            b.child(
                                item_row(SharedString::from(format!("group-{id}")), Part::List, false, motion, cx)
                                    .py_1()
                                    .gap_2()
                                    .text_xs()
                                    .child(fold_chevron(group.folded))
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
                                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold_group(&id, cx)))
                                    .when(manual, |b| {
                                        // Dropped on a heading, a row goes first under it.
                                        b.drag_over::<DraggedWorktree>(move |style, dragged, _, _| {
                                            if dragged.goes_in(&over, None) {
                                                style.bg(rgb(SECONDARY))
                                            } else {
                                                style
                                            }
                                        })
                                        .on_drop::<DraggedWorktree>(
                                            cx.listener(move |this, dragged: &DraggedWorktree, _, cx| {
                                                if dragged.goes_in(&target, None) {
                                                    this.drop_in_heading(&dragged.key, &target, None, cx)
                                                }
                                            }),
                                        )
                                    }),
                            )
                        })
                        .children(group.rows.iter().map(|r| row(r, Some(&group.id))))
                }))
            });
    div().flex_1().min_h_0().flex().flex_col().child(header).child(
        list_area("sidebar-list", cx)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(pages)
            .child(heading)
            .children(notice)
            .child(rows),
    )
}

/// The sidebar, drawn at `place`. `settings`, while the settings are open in categories, takes the place of the logo,
/// the pages and the worktrees.
pub fn render(
    live: &Live,
    state: &SidebarState,
    list: List,
    place: Place,
    accounts_open: bool,
    settings: Option<AnyElement>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let drawer = place.drawer();
    let collapsed = state.collapsed && drawer.is_none();
    let (width, labels) = match drawer {
        Some(width) => (width, 1.),
        None => (state.motion.width(), state.motion.labels()),
    };
    let content = match settings {
        Some(settings) => settings,
        None => {
            state
                .motion
                .draw(if drawer.is_some() { Drawn::Drawer } else { Drawn::Beside });
            let look = Look {
                collapsed,
                labels,
                motion: &state.motion,
                over: place.over(),
            };
            render_list(live, state, list, look, cx).into_any_element()
        }
    };
    // In the drawer, it closes the drawer.
    let footer = div()
        .flex_none()
        .border_t_1()
        .border_color(rgb(SIDEBAR_BORDER))
        .p_2()
        .child(
            button_row("sidebar-accounts", accounts_open)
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
            button_row("fold", false)
                .child(slot(icon("panel-left", 18., rgb(ROW_TEXT))))
                .when(!collapsed, |b| {
                    b.child(div().flex_1().child(if drawer.is_some() { "閉じる" } else { "畳む" }))
                        .child(kbd(shortcut("B")))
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
        .child(content)
        .child(footer)
        .when(!collapsed && drawer.is_none(), |b| {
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

/// The bar over the page while the window is narrow, as gasho-web's on a phone: the button that opens the sidebar
/// over the page, the logo, and 「再接続中…」 while the connection is down (`connected`: up).
pub fn render_top_bar(connected: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .h(px(TOP_BAR))
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .border_b_1()
        .border_color(rgb(SIDEBAR_BORDER))
        .child(
            div()
                .id("sidebar-open")
                .flex_none()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_MD))
                .cursor_pointer()
                .hover(|b| b.bg(rgb(SECONDARY)))
                .child(icon("panel-left", 18., rgb(ROW_TEXT)))
                .on_click(cx.listener(|this, _, _, cx| this.open_drawer(cx))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("🙏")
                .child("Gasho"),
        )
        // gasho-web shows the connection in a session's footer, and here only while it is down.
        .when(!connected, |b| {
            b.child(
                div()
                    .ml_auto()
                    .flex_none()
                    .text_xs()
                    .text_color(rgb(DESTRUCTIVE))
                    .child("再接続中…"),
            )
        })
}

/// The sidebar (`sidebar`, drawn by [`render`] with the drawer's width, `width`) over the page, on a ground that
/// closes it when pressed: `shown` of the sidebar in the window, slid in from its left edge, on the ground's `backdrop`
/// opacity ([`Motion::drawer`]). It holds the page off while it slides out too, as gasho-web's does.
pub fn render_drawer(
    sidebar: AnyElement,
    width: f32,
    (shown, backdrop): (f32, f32),
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    div()
        .id("drawer")
        .absolute()
        .inset_0()
        .occlude()
        .child(
            div()
                .id("drawer-backdrop")
                .absolute()
                .inset_0()
                // gasho-web's neutral-950/40.
                .bg(rgba(0x0a0a0a66))
                .opacity(backdrop)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_drawer(cx))),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(-(1. - shown) * width))
                .h_full()
                .shadow_2xl()
                .child(sidebar),
        )
}

/// Which page of the sidebar a route is, if one.
fn route_page(route: &Route) -> Option<&'static str> {
    match route {
        Route::Home => Some("home"),
        Route::Devices => Some("devices"),
        Route::Plugins => Some("plugins"),
        Route::Beta => Some("beta"),
        Route::Settings => Some("settings"),
        Route::Session { .. } | Route::Worktree { .. } => None,
        #[cfg(feature = "just-chat")]
        Route::JustChat => Some("chat"),
    }
}

/// A row of the sidebar: 36 high, its icon in a 20 square, the open one's text brighter. Folded, it keeps its
/// padding, and the icon stays where it was, as the sidebar narrows.
fn nav_row(id: impl Into<ElementId>, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .min_h(px(36.))
        .flex()
        .items_center()
        .gap_3()
        .px(px(10.))
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .text_color(rgb(if active { FOREGROUND } else { ROW_TEXT }))
}

/// A row of the sidebar's top or foot, the open one and the hovered one on a ground of their own.
pub(super) fn button_row(id: impl Into<ElementId>, active: bool) -> Stateful<Div> {
    nav_row(id, active)
        .when(active, |b| b.bg(rgb(SECONDARY)))
        .when(!active, |b| {
            b.hover(|b| b.bg(rgb(ROW_HOVER)).text_color(rgb(FOREGROUND)))
        })
}

/// A row of the sidebar's list, `id` in `part`. Its part's highlight goes under it as the mouse comes over it, and
/// the ground glides to it once it is picked (`active`), after which it is its own.
pub(super) fn item_row(
    id: impl Into<ElementId>,
    part: Part,
    active: bool,
    motion: &Motion,
    cx: &Context<Root>,
) -> Stateful<Div> {
    let id = id.into();
    let gliding = active && motion.pick(&id);
    let hovered = id.clone();
    nav_row(id.clone(), active)
        .when(active && !gliding, |b| b.bg(rgb(SECONDARY)))
        .when(!active, |b| b.hover(|b| b.text_color(rgb(FOREGROUND))))
        // Not while a row is dragged, as gasho-web's.
        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
            if *over && !cx.has_active_drag() {
                this.sidebar.motion.hover(Some(hovered.clone()));
                cx.notify();
            }
        }))
        .child(motion.lay(id, part))
}

/// The sidebar's list, `id`, of the rows of [`item_row`]: the mouse leaving it fades the highlights where they are.
pub(super) fn list_area(id: &'static str, cx: &Context<Root>) -> Stateful<Div> {
    div().id(id).on_hover(cx.listener(|this, over: &bool, _, cx| {
        if !*over {
            this.sidebar.motion.hover(None);
            cx.notify();
        }
    }))
}

pub(super) fn slot(child: impl IntoElement) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .child(child)
}

/// A badge at the right of a row, which fades in as it comes.
fn count(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(RADIUS_SM))
        .bg(rgb(SECONDARY))
        .text_size(px(11.))
        .text_color(rgb(0xd4d4d4))
        .child(label.into())
        .with_animation("badge", BADGE.animation(), |badge, opacity| badge.opacity(opacity))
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

fn status_color(status: WorktreeStatus) -> u32 {
    match status {
        WorktreeStatus::Waiting | WorktreeStatus::Busy => AMBER,
        WorktreeStatus::Idle => EMERALD,
        WorktreeStatus::Unknown => UNKNOWN_DOT,
        WorktreeStatus::None => NEUTRAL_DOT,
    }
}

/// Whether a worktree's dot pings: while its most pressing session works or waits (gasho-web's `StatusDot`).
fn status_ping(status: WorktreeStatus) -> Ping {
    Ping::if_working(matches!(status, WorktreeStatus::Busy | WorktreeStatus::Waiting))
}

/// A worktree's dot: that of its most pressing session, which pings while it works or waits, and a bell in its place
/// while one of its sessions has a notification not read yet (gasho-web's `worktreeDot`).
pub(super) fn worktree_dot(entry: &WorktreeEntry, unread: &Unread) -> StatusDot {
    if entry
        .sessions
        .iter()
        .any(|s| unread.has(&entry.machine_id, &s.session_id))
    {
        return StatusDot::Bell;
    }
    let status = entry.status();
    StatusDot::Dot {
        color: status_color(status),
        ping: status_ping(status),
    }
}

fn render_row(
    list: &List,
    row: &Row,
    group: Option<&str>,
    look: Look,
    several: bool,
    unread: &Unread,
    cx: &Context<Root>,
) -> AnyElement {
    let collapsed = look.collapsed;
    let grouping = list.grouping;
    let entry = &list.entries[row.index];
    let open = list.open == Some(entry.key.as_str());
    let selected = list.selection.contains(&entry.key);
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
    let button = item_row(id, Part::List, open, look.motion, cx)
        .py_1()
        .when(grouping == Grouping::Flat, |b| {
            let parent = row.under.map(|i| list.entries[i].key.clone());
            let dragged = DraggedWorktree {
                key: entry.key.clone(),
                parent: parent.clone(),
                group: None,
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
        .when_some(group.filter(|_| grouping == Grouping::Manual), |b, group| {
            let parent = row.under.map(|i| list.entries[i].key.clone());
            let dragged = DraggedWorktree {
                key: entry.key.clone(),
                parent: parent.clone(),
                group: Some(group.to_owned()),
                title: entry.title().to_owned().into(),
            };
            let over = (entry.key.clone(), group.to_owned(), parent);
            let target = over.clone();
            b.on_drag(dragged, |dragged, _, _, cx| {
                cx.new(|_| DragGhost(dragged.title.clone()))
            })
            .drag_over::<DraggedWorktree>(move |style, dragged, _, _| {
                if dragged.key != over.0 && dragged.goes_in(&over.1, over.2.as_deref()) {
                    style.bg(rgb(SECONDARY))
                } else {
                    style
                }
            })
            .on_drop::<DraggedWorktree>(cx.listener(move |this, dragged: &DraggedWorktree, _, cx| {
                let (key, group, parent) = &target;
                if dragged.key != *key && dragged.goes_in(group, parent.as_deref()) {
                    this.drop_in_heading(&dragged.key, group, Some(key), cx)
                }
            }))
        })
        .when(selected, |b| {
            b.relative().child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(RADIUS_MD))
                    .bg(rgba(SELECTED_BG))
                    .border_1()
                    .border_color(rgba(SELECTED_RING)),
            )
        })
        .child(slot(status_dot(
            SharedString::from(format!("sidebar-ping-{}", entry.key)),
            worktree_dot(entry, unread),
            8.,
            look.over,
        )))
        .when(look.labelled(), |b| {
            b.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .opacity(look.labels)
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
        })
        .when(!collapsed, |b| b.when_some(badge, |b, badge| b.child(count(badge))))
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            if event.modifiers().shift {
                this.select_worktrees_to(&key, cx);
                // The keys come to the sidebar, as to Web's row pressed: Esc lets the rows go.
                window.focus(&this.focus);
            } else {
                this.pick_worktree(&key, cx)
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                this.open_worktree_menu(&menu_key, event.position, cx);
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
            .child(fold_chevron(row.folded))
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
fn render_filter(
    state: &SidebarState,
    repos: &[String],
    manual_offered: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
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
    let body = div()
        .id("repo-filter-menu")
        .occlude()
        .min_h_0()
        .overflow_y_scroll()
        .p_1()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .flex()
        .flex_col()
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
                (Grouping::Manual, "group-manual", "手で決めた状態"),
            ]
            .into_iter()
            // Not offered with an older gasho-hub, which keeps no headings, unless it is the one picked.
            .filter(|(grouping, ..)| *grouping != Grouping::Manual || manual_offered || state.grouping == *grouping)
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
        );
    deferred(
        div().absolute().top(px(40.)).right(px(8.)).child(enter::panel(
            "repo-filter-enter",
            div()
                .w(px((state.width - 16.).min(224.)))
                .max_h(px(320.))
                .flex()
                .flex_col(),
            div()
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(rgb(SIDEBAR_BORDER))
                .bg(rgb(super::theme::POPOVER))
                .shadow_lg(),
            body,
        )),
    )
    .with_priority(1)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use gasho_gpui::config;
    use gasho_gpui::state::{CommandResult, MachineInfo, SessionStatus};
    use gasho_gpui::worktree::{self, grouping};
    use gasho_gpui::ws;
    use gpui::{Keystroke, MouseMoveEvent, point};

    use gasho_gpui::worktree::Renamed;

    use super::super::dialogs::{Dialog, Menu, OpenMenu, plan_names};
    use super::super::tests::root_for_test;
    use super::super::{NAMES_SEARCH, Screen, SidePanel, WorktreeKey, worktree_key};
    use super::*;

    /// The paths of the rows of each category of the sidebar as it shows now, by the category's id.
    fn shown_groups(root: &Root) -> Vec<(String, Vec<String>)> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let entries = root.sidebar_entries(live, live.machines.list.worktrees().to_vec());
        let (rows, groups) = root.sidebar_rows(live, &entries, None);
        assert!(rows.is_empty());
        groups
            .iter()
            .map(|g| {
                (
                    g.id.clone(),
                    g.rows.iter().map(|r| entries[r.index].path.clone()).collect(),
                )
            })
            .collect()
    }

    /// gasho-hub keeps the headings h1 (進行中) and h2 (レビュー待ち), and /a is put under h1.
    fn with_headings(root: &mut Root) {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.server = Some(
            serde_json::from_value(serde_json::json!({
                "headings": [{"id": "h1", "title": "進行中"}, {"id": "h2", "title": "レビュー待ち"}]
            }))
            .unwrap(),
        );
        live.machines.list[0].worktree_headings = [("/a".to_owned(), "h1".to_owned())].into();
    }

    fn groups_of(pairs: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
        pairs
            .iter()
            .map(|(id, paths)| ((*id).to_owned(), paths.iter().map(|p| (*p).to_owned()).collect()))
            .collect()
    }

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
            live.machines.list = machines().into();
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
    fn the_file_is_left_alone_while_the_sidebar_stays_as_kept() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.toggle_sidebar(cx);
                assert!(saved(&path).collapsed);
                // Gone: nothing reads it again until the sidebar changes.
                std::fs::remove_file(&path).unwrap();
                root.keep_sidebar();
                assert_eq!(root.notice, None);
                root.toggle_sidebar(cx);
                assert!(root.notice.is_some(), "the file was read again");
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
    fn folding_moves_the_width_by_the_spring_and_dragging_the_edge_moves_it_at_once() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let t0 = Instant::now();
                let ms = Duration::from_millis;
                let frame = |root: &mut Root, at: Duration| root.sidebar.follow(1024., t0 + at);
                root.sidebar.fit(1024.);
                frame(root, ms(0));
                assert!(!root.sidebar.motion.moving(), "as it was left, nothing moves");

                root.toggle_sidebar(cx);
                frame(root, ms(16));
                assert!(root.sidebar.motion.moving());
                frame(root, ms(100));
                let width = root.sidebar.motion.width();
                assert!(COLLAPSED < width && width < WIDTH, "{width}");
                frame(root, ms(16 + 450));
                assert_eq!(root.sidebar.motion.width(), COLLAPSED);
                assert!(!root.sidebar.motion.moving());

                root.toggle_sidebar(cx);
                frame(root, ms(1000));
                frame(root, ms(1000 + 450));
                assert_eq!(root.sidebar.motion.width(), WIDTH);
                let drag = |x: f32| MouseMoveEvent {
                    position: point(px(x), px(10.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                };
                root.start_resize(1, cx);
                root.resize_to(&drag(300.), cx);
                frame(root, ms(2000));
                assert_eq!(root.sidebar.motion.width(), 300.);
                assert!(!root.sidebar.motion.moving());
                root.stop_resize(cx);
                frame(root, ms(2016));
                assert!(!root.sidebar.motion.moving());
                // Pressed twice, it springs back to its own width.
                root.start_resize(2, cx);
                frame(root, ms(2032));
                frame(root, ms(2132));
                let width = root.sidebar.motion.width();
                assert!(WIDTH < width && width < 300., "{width}");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_drawer_closed_by_esc_slides_out_before_it_is_gone() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let t0 = Instant::now();
                let ms = Duration::from_millis;
                let frame = |root: &mut Root, at: Duration| root.sidebar.follow(700., t0 + at);
                root.sidebar.fit(700.);
                frame(root, ms(0));
                assert_eq!(root.sidebar.motion.drawer(), (0., 0.));

                root.open_drawer(cx);
                frame(root, ms(16));
                frame(root, ms(166));
                let (shown, backdrop) = root.sidebar.motion.drawer();
                assert!(
                    0. < shown && shown < 1. && 0. < backdrop && backdrop < 1.,
                    "{shown} {backdrop}"
                );
                frame(root, ms(16 + 450));
                assert_eq!(root.sidebar.motion.drawer(), (1., 1.));

                assert!(root.escape_last(false, cx));
                assert!(!root.sidebar.drawer);
                frame(root, ms(1000));
                frame(root, ms(1100));
                let (shown, _) = root.sidebar.motion.drawer();
                assert!(0. < shown && shown < 1., "{shown}");
                assert!(root.sidebar.motion.moving());
                frame(root, ms(1000 + 450));
                assert_eq!(root.sidebar.motion.drawer(), (0., 0.));
                assert!(!root.sidebar.motion.moving());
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
                let first = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen")
                    };
                    root.sidebar_entries(live, live.machines.list.worktrees().to_vec())[0]
                        .path
                        .clone()
                };
                root.pick_grouping(Grouping::Repo, cx);
                assert_eq!(first(root), "/a");
                root.pick_grouping(Grouping::Flat, cx);
                assert_eq!(first(root), "/c");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_headings_show_only_with_a_gasho_hub_that_keeps_them() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.pick_grouping(Grouping::Manual, cx);
                // An older gasho-hub: the worktrees show ungrouped, in the order dragged into.
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen")
                };
                assert_eq!(root.shown_grouping(live), Grouping::Flat);
                with_headings(root);
                assert_eq!(
                    shown_groups(root),
                    groups_of(&[("h1", &["/a"]), ("h2", &[]), (grouping::OTHER, &["/b", "/c"])])
                );
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_order_within_a_heading_is_kept_on_this_device() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                with_headings(root);
                root.pick_grouping(Grouping::Manual, cx);
                let (b, c) = (worktree::key("m1", "/b"), worktree::key("m1", "/c"));
                root.drop_in_heading(&c, grouping::OTHER, Some(&b), cx);
                assert_eq!(root.sidebar.move_error.as_ref().map(|(text, _)| text), None);
                assert_eq!(
                    shown_groups(root),
                    groups_of(&[("h1", &["/a"]), ("h2", &[]), (grouping::OTHER, &["/c", "/b"])])
                );
                let kept = saved(&path);
                assert_eq!(kept.grouping, Grouping::Manual);
                assert_eq!(kept.heading_order[grouping::OTHER], [c.clone(), b.clone()]);

                // Opened again: the same order.
                root.restore_sidebar(kept);
                with_headings(root);
                assert_eq!(shown_groups(root)[2].1, ["/c", "/b"]);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn a_row_dropped_under_another_heading_is_put_there_on_gasho_hub() {
        use std::{net::TcpListener, sync::mpsc, thread, time::Duration};

        gpui::Application::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..2 {
                    let wire: serde_json::Value =
                        serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                with_headings(root);
                root.pick_grouping(Grouping::Manual, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));

                let (a, b) = (worktree::key("m1", "/a"), worktree::key("m1", "/b"));
                // On the empty heading h2: it shows there at once, before gasho-hub answers.
                root.drop_in_heading(&b, "h2", None, cx);
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["type"], "worktree.place");
                assert_eq!(
                    (&wire["machine"], &wire["path"], &wire["heading"]),
                    (&"m1".into(), &"/b".into(), &"h2".into())
                );
                assert_eq!(
                    shown_groups(root),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/b"]), (grouping::OTHER, &["/c"])])
                );
                // gasho-hub keeps it and sends the machine again.
                let request_id = wire["requestId"].as_str().unwrap().to_owned();
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                root.place_result(&request_id, &ok, cx);
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].worktree_headings.insert("/b".into(), "h2".into());
                }
                assert_eq!(shown_groups(root)[1].1, ["/b"]);

                // To 「その他」, before /c: put under none. Refused, it goes back.
                root.drop_in_heading(&a, grouping::OTHER, Some(&worktree::key("m1", "/c")), cx);
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["path"], "/a");
                assert!(wire.get("heading").is_none());
                assert_eq!(shown_groups(root)[2].1, ["/a", "/c"]);
                let refused = CommandResult {
                    ok: false,
                    error: Some("見出しがありません".into()),
                    ..Default::default()
                };
                root.place_result(wire["requestId"].as_str().unwrap(), &refused, cx);
                assert_eq!(
                    shown_groups(root),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/b"]), (grouping::OTHER, &["/c"])])
                );
                // Told under the heading, as gasho-web's `moveRow`, and not in a band over every screen.
                assert_eq!(
                    root.sidebar.move_error.as_ref().map(|(text, _)| text.as_str()),
                    Some("「a」を移せませんでした（見出しがありません）。")
                );
                assert_eq!(root.notice, None);

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            server.join().unwrap();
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

    /// The worktrees selected together, in the order they show.
    fn selected(root: &Root) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.selected_worktrees(live)
    }

    #[test]
    fn shift_selects_the_worktrees_from_the_one_opened_to_the_one_pressed() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                // sb's worktree /b is open: the range starts from it, and stays there for the next press with Shift.
                root.select_worktrees_to(&c, cx);
                assert_eq!(selected(root), [b.clone(), c.clone()]);
                root.select_worktrees_to(&a, cx);
                assert_eq!(selected(root), [a.clone(), b.clone()]);
                // The menu of one of them is theirs; that of another row is its own.
                let at = point(px(0.), px(0.));
                root.open_worktree_menu(&a, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktrees(keys), .. }) if *keys == [a.clone(), b.clone()]));
                root.open_worktree_menu(&c, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktree(key), .. }) if *key == c));

                // Pressed without Shift: they are let go, and a range starts from the one pressed.
                root.open_worktree(&c, cx);
                assert!(selected(root).is_empty());
                root.select_worktrees_to(&a, cx);
                assert_eq!(selected(root), [a.clone(), b.clone(), c.clone()]);
                root.clear_worktree_selection(cx);
                assert!(selected(root).is_empty());
                // One alone has its own menu.
                root.select_worktrees_to(&c, cx);
                assert_eq!(selected(root), std::slice::from_ref(&c));
                root.open_worktree_menu(&c, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktree(key), .. }) if *key == c));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn renaming_the_worktrees_selected_shows_each_before_and_after_and_sends_only_once_applied() {
        use std::{net::TcpListener, sync::mpsc, thread, time::Duration};

        gpui::Application::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..4 {
                    let wire: serde_json::Value =
                        serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.pick_grouping(Grouping::Flat, cx);
                // Selected before gasho-hub is there: opening /a asks for its session's transcript.
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                root.open_worktree(&a, cx);
                root.select_worktrees_to(&c, cx);
                let keys = selected(root);
                assert_eq!(keys, [a.clone(), b.clone(), c.clone()]);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list[0].worktree_names = [
                    ("/a".to_owned(), "feat-a".to_owned()),
                    ("/b".to_owned(), "feat-b".to_owned()),
                ]
                .into();
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));

                let plan = |root: &Root, search: &str, replacement: &str| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let Some(Dialog::WorktreeNames(d)) = &live.dialog else {
                        panic!("expected the renaming of the worktrees selected");
                    };
                    plan_names(live, d, search, replacement)
                        .into_iter()
                        .map(|p| (p.before, p.after))
                        .collect::<Vec<_>>()
                };
                let dialog = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    match &live.dialog {
                        Some(Dialog::WorktreeNames(d)) => Some((d.busy.len(), d.failed.clone(), d.renamed.clone())),
                        Some(_) => panic!("another dialog is open"),
                        None => None,
                    }
                };
                let renamed = |name: &str| Renamed::Named(name.into());

                // Before and after, for each of them, before anything is sent.
                assert!(root.open_worktree_names(keys.clone(), cx));
                assert_eq!(
                    plan(root, "feat-", ""),
                    [
                        ("feat-a".to_owned(), renamed("a")),
                        ("feat-b".to_owned(), renamed("b")),
                        ("c".to_owned(), Renamed::Unchanged)
                    ]
                );
                // Cancelled: nothing is sent (the first message gasho-hub gets is from the one applied below).
                root.set_value(NAMES_SEARCH, "feat-", cx);
                root.close_modal(cx);
                assert_eq!(dialog(root), None);

                // Applied: those that change are renamed as one is, and it closes once every one is answered.
                assert!(root.open_worktree_names(keys.clone(), cx));
                assert_eq!(root.value(NAMES_SEARCH, cx), "");
                root.set_value(NAMES_SEARCH, "feat-", cx);
                root.rename_worktrees(cx);
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                let mut requests = Vec::new();
                for (path, name) in [("/a", "a"), ("/b", "b")] {
                    let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                    assert_eq!(wire["type"], "worktree.name");
                    assert_eq!(
                        (&wire["machine"], &wire["path"], &wire["name"]),
                        (&"m1".into(), &path.into(), &name.into())
                    );
                    requests.push(wire["requestId"].as_str().unwrap().to_owned());
                }
                assert_eq!(dialog(root).map(|d| d.0), Some(2));
                root.close_modal(cx);
                root.dialog_result(&requests[0], &ok, cx);
                assert_eq!(
                    dialog(root).map(|d| d.0),
                    Some(1),
                    "it stays open while one is not answered"
                );
                root.dialog_result(&requests[1], &ok, cx);
                assert_eq!(dialog(root), None);

                // One refused: it tells why, and the one renamed is not replaced in again.
                assert!(root.open_worktree_names(keys, cx));
                root.set_value(NAMES_SEARCH, "feat-", cx);
                root.rename_worktrees(cx);
                let requests: Vec<String> = (0..2)
                    .map(|_| {
                        let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                        wire["requestId"].as_str().unwrap().to_owned()
                    })
                    .collect();
                root.dialog_result(&requests[0], &ok, cx);
                let refused = CommandResult {
                    ok: false,
                    error: Some("オフラインです".into()),
                    ..Default::default()
                };
                root.dialog_result(&requests[1], &refused, cx);
                let (busy, failed, done) = dialog(root).unwrap();
                assert_eq!(busy, 0);
                assert_eq!(
                    failed.get(&b).map(SharedString::as_str),
                    Some("名前を変えられませんでした: オフラインです")
                );
                assert_eq!(done, [a.clone()].into());
                assert_eq!(plan(root, "feat-", "")[0], ("feat-a".to_owned(), Renamed::Unchanged));
                assert_eq!(plan(root, "feat-", "")[1], ("feat-b".to_owned(), renamed("b")));
                assert!(sent_rx.try_recv().is_err(), "nothing else was sent");

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn a_window_narrower_than_768_has_no_sidebar_beside_the_page() {
        assert!(is_narrow(767.));
        assert!(!is_narrow(768.));
        assert!(!is_narrow(1280.));
        assert_eq!(drawer_width(720.), 272.);
        assert_eq!(drawer_width(300.), 255.);
    }

    fn route(root: &Root) -> Route {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        live.route.clone()
    }

    #[test]
    fn the_sidebar_opens_over_a_narrow_window_and_closes_once_widened() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                // Wide, the button of the top bar opens nothing.
                root.sidebar.fit(1024.);
                root.open_drawer(cx);
                assert!(!root.sidebar.narrow && !root.sidebar.drawer);

                root.sidebar.fit(700.);
                assert!(root.sidebar.narrow && !root.sidebar.drawer);
                root.open_drawer(cx);
                assert!(root.sidebar.drawer);
                // Ctrl+B closes it again, folding nothing.
                root.toggle_sidebar(cx);
                assert!(!root.sidebar.drawer && !root.sidebar.collapsed);
                root.toggle_sidebar(cx);
                assert!(root.sidebar.drawer);
                root.close_drawer(cx);
                assert!(!root.sidebar.drawer);
                assert_eq!(written(&path), serde_json::Value::Null);

                // Widened while it is open, the sidebar is beside the page again, as it was.
                root.open_drawer(cx);
                root.sidebar.fit(1024.);
                assert!(!root.sidebar.narrow && !root.sidebar.drawer && !root.sidebar.collapsed);
                root.sidebar.fit(700.);
                assert!(!root.sidebar.drawer);
                root.sidebar.fit(1024.);
                root.toggle_sidebar(cx);
                assert!(root.sidebar.collapsed && !root.sidebar.drawer);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_sidebar_command_opens_the_drawer_when_narrow_and_folds_or_unfolds_when_wide() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let label = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let (entries, rows) = root.sidebar_list(live);
                    root.palette_entries(live, &entries, &rows)
                        .into_iter()
                        .find(|entry| matches!(entry.command, super::super::Command::Sidebar))
                        .unwrap()
                        .item
                        .label
                };

                root.sidebar.fit(768.);
                assert_eq!(label(root), "サイドバーを畳む");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.collapsed && saved(&path).collapsed);

                root.sidebar.fit(767.);
                assert_eq!(label(root), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert_eq!(label(root), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert!(root.sidebar.collapsed && saved(&path).collapsed);

                root.sidebar.fit(768.);
                assert_eq!(label(root), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(!root.sidebar.collapsed && !root.sidebar.drawer && !saved(&path).collapsed);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn picking_a_row_in_the_drawer_opens_it_and_closes_the_drawer() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.sidebar.fit(700.);
                root.open_drawer(cx);
                root.pick_worktree(&worktree::key("m1", "/a"), cx);
                assert!(!root.sidebar.drawer);
                assert_eq!(
                    route(root),
                    Route::Session {
                        machine: "m1".into(),
                        session_id: "sa".into()
                    }
                );

                root.open_drawer(cx);
                root.pick_page(Route::Settings, cx);
                assert!(!root.sidebar.drawer);
                assert_eq!(route(root), Route::Settings);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn esc_closes_the_drawer_after_stopping_the_work_and_before_the_panel() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let sb = &mut live.machines.list[0].sessions[1];
                sb.managed = true;
                sb.status = SessionStatus::Busy;
                root.sidebar.fit(700.);
                root.open_drawer(cx);
                root.panel = SidePanel::Graph { repo: None };

                // In the message box of the session at work, Esc stops it (here, failing with no gasho-hub).
                assert!(root.escape_last(true, cx));
                assert!(root.sidebar.drawer);
                let error = root.detail_ref().and_then(|d| d.error.clone()).unwrap_or_default();
                assert!(error.starts_with("中断できませんでした"), "{error}");

                // Once the session stopped, Esc closes the drawer, even from the message box, and the panel stays.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list[0].sessions[1].status = SessionStatus::Idle;
                assert!(root.escape_last(true, cx));
                assert!(!root.sidebar.drawer);
                assert!(root.panel == SidePanel::Graph { repo: None });
                // Only out of the message box, the next one closes the panel.
                assert!(!root.escape_last(true, cx));
                assert!(root.escape_last(false, cx));
                assert!(root.panel == SidePanel::None);
                assert!(!root.escape_last(false, cx));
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

    #[test]
    fn a_worktree_s_dot_is_its_most_pressing_session_s_and_a_bell_while_one_has_a_notification_not_read() {
        fn session(id: &str, cwd: &str, status: &str) -> serde_json::Value {
            serde_json::json!({"sessionId": id, "cwd": cwd, "managed": true, "status": status})
        }
        let mut machines = gasho_gpui::state::Machines::default();
        let serving = |machines: &mut gasho_gpui::state::Machines, connected: bool| {
            machines.list = vec![
                serde_json::from_value::<MachineInfo>(serde_json::json!({
                    "id": "m1", "name": "box", "connected": connected,
                    "sessions": [session("s1", "/a", "busy"), session("s2", "/a", "idle"), session("s3", "/b", "idle")]
                }))
                .unwrap(),
            ]
            .into();
        };
        let dots = |machines: &gasho_gpui::state::Machines| {
            let unread = Unread::of(machines);
            let mut dots: Vec<(String, StatusDot)> = machines
                .list
                .worktrees()
                .iter()
                .map(|w| (w.path.clone(), worktree_dot(w, &unread)))
                .collect();
            dots.sort_by(|a, b| a.0.cmp(&b.0));
            dots.into_iter().map(|(_, dot)| dot).collect::<Vec<_>>()
        };
        let dot = |color, ping| StatusDot::Dot { color, ping };

        serving(&mut machines, true);
        assert_eq!(dots(&machines), [dot(AMBER, Ping::Pinging), dot(EMERALD, Ping::Still)]);
        // The session at rest in /a has one.
        machines.notifications = vec![
            serde_json::from_value(
                serde_json::json!({"id": "n1", "machine": "m1", "sessionId": "s2", "kind": "done", "title": "n1"}),
            )
            .unwrap(),
        ];
        assert_eq!(dots(&machines), [StatusDot::Bell, dot(EMERALD, Ping::Still)]);
        // Offline, the state is not known; what was not read stays so.
        serving(&mut machines, false);
        assert_eq!(dots(&machines), [StatusDot::Bell, dot(UNKNOWN_DOT, Ping::Still)]);
        assert_eq!(status_color(WorktreeStatus::None), NEUTRAL_DOT, "without sessions");
    }
}
