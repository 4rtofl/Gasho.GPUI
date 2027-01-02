// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The left pane, as gasho-web's sidebar: the logo, the pages, the worktrees of all working servers (nested under the
//! worktree they were started from, narrowed to some repositories), and the button that folds it to its icons.

use crate::ui::theme::{AMBER_200, AMBER_400, Shade, is_light, overlay, rgb, shadow};
use crate::ui::theme::{NEUTRAL_300, NEUTRAL_900, NEUTRAL_950};
#[cfg(feature = "canary")]
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use egpui::motion::{Easing, Tween as SidebarTween};
use egpui::{Sidebar, SidebarLook, SidebarRow, SidebarSection, SidebarTrigger};
use gasho_gpui::i18n;
use gasho_gpui::sidebar_ui_state::{
    FAILED, RowMark, failed_badge_tip, filter_label, list_title, row_badge, row_description, row_mark, row_tip,
};
use gasho_gpui::state::SidebarFailure;
use gasho_gpui::worktree::grouping::{Group, Grouping};
use gasho_gpui::worktree::{RepoChoice, Row, WorktreeEntry, WorktreeStatus};
use std::time::Duration;

use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, Bounds, Context, Div, ElementId, Entity, FocusHandle, FontWeight,
    HoverListenerMode, Hsla, MouseButton, MouseDownEvent, Pixels, Point, Rgba, ScrollHandle, SharedString, Stateful,
    Window, anchored, canvas, deferred, div, point, prelude::*, px,
};

use gasho_gpui::motion::{Tween, ease};

use super::anim::{self, GroupHoverExt, HoverColors, HoverColorsExt, Hovered, Slots, Turn};
use super::dialogs::RemoveInTurn;
use super::focus_ring::FocusRingExt;
use super::icons::icon;
use super::session_tabs::Unread;
use super::tab_stops::{self, BUTTON_KEYS, KeyedExt, Stop, Stops, act, on_keys};
use super::theme::{
    AMBER, CARD, DESTRUCTIVE, EMERALD, FOREGROUND, NEUTRAL_400, NEUTRAL_DOT, Ping, RADIUS_LG, RADIUS_MD, RED_200,
    RED_500, RING, SECONDARY, SIDEBAR_BG, SIDEBAR_BORDER, SUBTLE_FG, SUBTLE_ON_GRAY, StatusDot, Tint, TwShadow, TwText,
    UNKNOWN_DOT, alpha, dot, row_hover_bg, selected_bg, selected_fg, selected_subtle_fg, status_dot,
};
use super::{Command, Live, Root, Route, Screen, settings, touch, trial, window_controls};
use sorting::SortList;
use view::SidebarView;

#[cfg(feature = "canary")]
pub(super) mod add_repo;
mod filter;
pub(super) mod heading;
pub(super) mod items;
#[cfg(all(test, target_os = "linux"))]
mod key_tests;
pub(super) mod more;
#[cfg(feature = "canary")]
pub(super) mod plugin_list;

pub(super) use heading::{Launching, launch_menu_items};
pub(super) mod reactions;
pub(super) mod sorting;
#[cfg(feature = "canary")]
pub(super) mod tiles;
pub(super) mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

/// A badge coming (`initial={{ opacity: 0 }}`, no transition): framer-motion's own for an opacity.
const BADGE: Tween = Tween::FRAMER_DEFAULT;

pub const WIDTH: f32 = 248.;
pub const MIN_WIDTH: f32 = 200.;
pub const MAX_WIDTH: f32 = 360.;
/// What the sidebar leaves the window at its widest: the narrowest panel and a strip of the conversation beside it.
const LEAVES: f32 = super::dock_panel::MIN_WIDTH + super::dock_panel::CONVERSATION_MIN;
pub const COLLAPSED: f32 = 56.;
/// A window narrower than this has no sidebar beside the page, as gasho-web below `md`: the top bar opens it over the
/// page. The right panel lies over the conversation below 740 of room, so this leaves it as it is.
pub const NARROW: f32 = 768.;
/// The top bar's height, gasho-web's `h-12`.
pub(super) const TOP_BAR: f32 = 48.;
/// The height the list keeps at least, for about 4 rows, or else the part of the sidebar that stays scrolls with it as
/// one (gasho-web's `LIST_MIN`): a low window, or many pages of plugins, leaves none of it out of reach.
pub const LIST_MIN: f32 = 144.;
/// neutral-400: the text of a row that is not the open one.
pub(super) fn row_text() -> gpui::Rgba {
    NEUTRAL_400()
}
/// neutral-900: the ground of a row under the mouse.
fn row_hover() -> gpui::Rgba {
    NEUTRAL_900()
}
/// White at 4.5% and its ring at 25%: a row selected together with others, as Web marks it.
const SELECTED_BG: u8 = 0x0b;
const SELECTED_RING: u8 = 0x40;
/// `dark:text-amber-400` of a section's notice.
const SECTION_NOTICE: Shade = AMBER_400;

/// What dims the page behind the drawer (`bg-neutral-950/40`), as dark in Light, where the step of that name is not.
fn scrim() -> gpui::Rgba {
    if is_light() {
        alpha(0x0a0a0a, 0x66)
    } else {
        alpha(NEUTRAL_950(), 0x66)
    }
}

/// What the list shows, worked out once for the render and the keys that move through it.
pub struct List<'a> {
    pub entries: &'a Arc<Vec<WorktreeEntry>>,
    pub rows: &'a [Row],
    pub groups: &'a [Group],
    /// The grouping shown: the one picked, or none while it cannot be used ([`Root::shown_grouping`]).
    pub grouping: Grouping,
    /// Whether gasho-hub keeps the headings made by hand, so that 「手で決めた状態」 can be picked.
    pub manual_offered: bool,
    /// The key of the worktree open on the right.
    pub open: Option<&'a str>,
    /// The repositories it can be narrowed to, and the keys of those it is narrowed to.
    pub repos: &'a [RepoChoice],
    pub narrowed: &'a HashSet<String>,
    /// There are several working servers.
    pub several: bool,
    /// The worktrees selected together, by key.
    pub selection: &'a HashSet<String>,
    /// The worktrees removed in the background: their rows say 「削除中」.
    pub removals: &'a RemoveInTurn,
    /// The order shown is one dragged into: 「最後に使った順に戻す」 shows.
    pub ordered: bool,
}

/// 端末's badge: gasho-daemon on a working server, or the Gasho server itself, can be updated (gasho-web's
/// `updateToTell`, `hubUpdateToTell`), or a newer version of this app is out.
pub(super) fn devices_badge(live: &Live) -> Option<String> {
    (live.app_update
        || !gasho_gpui::bulk_update::targets(&live.machines).is_empty()
        || super::trial::senju_update_out(live))
    .then(|| i18n::text("sidebar-devices-update").into())
}

/// プラグイン's badge: how many plugins the catalog has a newer version of, or no longer lists.
fn plugins_badge(live: &Live) -> Option<String> {
    Some(super::plugins::update_count(live) + super::plugins::not_in_catalog_count(live))
        .filter(|n| *n > 0)
        .map(|n| n.to_string())
}

impl List<'_> {
    /// The worktrees' title: with the repositories it is narrowed to, in the menu's order.
    fn title(&self) -> String {
        list_title(self.repos, self.narrowed)
    }
}

pub fn is_narrow(window_width: f32) -> bool {
    window_width < NARROW
}

/// `width` as the sidebar takes it in a window `window_width` wide, as gasho-web's `clampSidebarWidth`: a whole number
/// of px within [`MIN_WIDTH`] and [`MAX_WIDTH`], narrower where the window has too little room beside it.
pub fn clamp_width(width: f32, window_width: f32) -> f32 {
    width.round().min(MAX_WIDTH).min(window_width - LEAVES).max(MIN_WIDTH)
}

/// A group's or a nest's chevron turning as it folds and unfolds (`transition-transform duration-200`).
/// The group of the button that folds what is nested under a worktree, which lights its chevron up.
const FOLD: &str = "sidebar-fold";

fn fold_chevron(folded: bool) -> impl IntoElement {
    anim::chevron_lit(
        "chevron",
        Turn::Quarter,
        !folded,
        12.,
        SUBTLE_FG(),
        FOLD,
        Tween::TRANSITION.lasting(200),
    )
}

/// An icon of a row of the sidebar, lit with its text under the pointer, and while its row is `active`.
fn row_icon(name: &'static str, active: bool) -> impl IntoElement {
    icon(
        name,
        18.,
        rgb(if active { selected_fg(FOREGROUND()) } else { row_text() }),
    )
    .group_hover_now(ROW, |icon| if active { icon } else { icon.text_color(FOREGROUND()) })
}

/// How the rows of the list are drawn in this frame.
#[derive(Clone, Copy)]
struct Look<'a> {
    active: bool,
    collapsed: bool,
    /// The labels' opacity: they fade out as the sidebar folds, and in as it unfolds.
    labels: f32,
    /// What egpui draws its rows with in the part they are in.
    row: &'a SidebarLook,
    /// The layer the rows' parts that go on moving are laid out over, if any: [`Root`]'s.
    over: Option<&'a Slots>,
    /// Dragged by the pointer: its text is as bright as under the pointer, which lights none while a row is dragged.
    lit: bool,
}

impl Look<'_> {
    /// Whether the rows have their labels: unfolded, or folded while the labels fade out.
    fn labelled(self) -> bool {
        !self.collapsed || self.labels > 0.
    }

    /// For the rows of an item drawn over the others, when `raised` ([`super::sortable::Sorter::raised`]): they draw
    /// their moving parts themselves, as a layer is drawn before them.
    fn raised(self, raised: bool, dragging: bool) -> Self {
        if raised {
            Self {
                over: None,
                lit: dragging,
                ..self
            }
        } else {
            self
        }
    }
}

/// What brings the row of the worktree opened into the list's view, as gasho-web's sidebar does once its `activeId`
/// changes (`scrollIntoView({ block: "nearest" })`): the open row's place as last drawn, and the worktree it was
/// brought into view for.
#[derive(Default)]
pub struct Reveal {
    open_row: Rc<Cell<Option<Bounds<Pixels>>>>,
    revealed: Rc<RefCell<Option<String>>>,
}

impl Reveal {
    /// The open row `row`, telling where it is drawn.
    fn at_open_row(&self, row: AnyElement) -> AnyElement {
        let at = self.open_row.clone();
        div()
            .relative()
            .child(row)
            .child(
                canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .into_any_element()
    }

    /// Put last in the list that scrolls in `scroll`: once `open` changes, scrolls it as little as brings the open
    /// row, drawn before it, whole into view.
    fn open_in_view(&self, open: Option<&str>, scroll: &ScrollHandle) -> impl IntoElement + use<> {
        let (at, revealed, scroll) = (self.open_row.clone(), self.revealed.clone(), scroll.clone());
        let open = open.map(str::to_owned);
        canvas(
            move |_, window, _| {
                if *revealed.borrow() == open {
                    return;
                }
                let Some(row) = at.get() else {
                    // Not drawn (narrowed out, folded away): brought into view once it is.
                    if open.is_none() {
                        *revealed.borrow_mut() = None;
                    }
                    return;
                };
                bring_into_view(row, &scroll, window);
                *revealed.borrow_mut() = open.clone();
            },
            |_, _, _, _| {},
        )
        .flex_none()
        .h_0()
    }
}

/// Scrolls the list in `scroll` as little as brings the part of it laid out at `row` whole into view, or its top where
/// it is too tall.
fn bring_into_view(row: Bounds<Pixels>, scroll: &ScrollHandle, window: &mut gpui::Window) {
    let view = scroll.bounds();
    let mut offset = scroll.offset();
    if row.top() < view.top() {
        offset.y += view.top() - row.top();
    } else if row.bottom() > view.bottom() {
        offset.y -= (row.bottom() - view.bottom()).min(row.top() - view.top());
    }
    if offset != scroll.offset() {
        scroll.set_offset(offset);
        window.request_animation_frame();
    }
}

/// `body`, the item `id` of the list `sorted`, which a press on it drags (or, without `press`, a press on a part of it
/// that says so). Lifted, it shows on a card with a shadow and a ring, as gasho-web's.
fn sortable(
    state: &SidebarView,
    sorted: SortList,
    id: String,
    generation: u64,
    press: bool,
    body: Div,
    cx: &Context<Root>,
) -> AnyElement {
    let lifted = state.sort.lifted(&sorted, &id);
    let pressed = (sorted.clone(), id.clone());
    let selector = format!("sortable-{id}");
    let body = body
        .debug_selector(move || selector)
        .relative()
        .rounded(px(RADIUS_LG))
        .when(lifted, |b| {
            // `bg-neutral-900 shadow-lg ring-1 ring-white/10`.
            b.bg(CARD()).shadow(TwShadow::Lg.layers()).child(
                div()
                    .absolute()
                    .top(px(-1.))
                    .left(px(-1.))
                    .right(px(-1.))
                    .bottom(px(-1.))
                    .rounded(px(RADIUS_LG + 1.))
                    .border_1()
                    .border_color(overlay(0x1a)),
            )
        })
        .when(press, |b| {
            let keyed = pressed.clone();
            b.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.press_sorted(pressed.0.clone(), &pressed.1, event.position, cx);
                    this.keep_from_drawer(cx);
                }),
            )
            .on_key_down(cx.listener(move |this, event, _, cx| this.sort_focused(event, &keyed.0, &keyed.1, cx)))
        });
    state.sort.item(sorted, id, generation, body).into_any_element()
}

/// The id of the row of the open page or worktree, which egpui's ground of the open row glides to: none for a page while
/// the pages have no rows (`tiles`).
fn active_id(live: &Live, open: Option<&str>, tiles: bool) -> SharedString {
    if let Some(page) = route_page(&live.route) {
        if tiles {
            return SharedString::default();
        }
        // A page hidden in 「その他のツール」 is shown there.
        return if items::items(live).hides(Some(page)) {
            "nav-more".into()
        } else {
            format!("nav-{page}").into()
        };
    }
    open.map_or_else(SharedString::default, |key| format!("worktree-{key}").into())
}

/// A section of the sidebar that Gasho draws: made, as egpui asks for it, from what [`Root`] keeps then. `build` gets
/// that, and the look of the part the section is in.
fn section(
    entity: &Entity<Root>,
    pinned: bool,
    build: impl Fn(&Root, &Live, &SidebarLook, &Context<Root>) -> AnyElement + 'static,
) -> SidebarSection {
    let entity = entity.clone();
    SidebarSection::new([]).pinned(pinned).content(move |look, _, cx| {
        entity.update(cx, |root, cx| {
            let root: &Root = root;
            match &root.screen {
                Screen::Connected(live) => build(root, live, look, cx),
                _ => div().into_any_element(),
            }
        })
    })
}

/// The icon of a row of the sidebar, in the color its text has now.
fn lit_icon(name: &'static str, active: bool) -> impl FnOnce(Hsla) -> AnyElement + 'static {
    move |color| {
        let color = if active {
            selected_fg(FOREGROUND()).into()
        } else {
            color
        };
        slot(icon(name, 18., color)).into_any_element()
    }
}

/// The pages: those set in the order set, 「その他のツール」, 設定, and, below the sidebar's width, アカウント; folded to
/// icons, the Reactions have a row under them too.
fn pages(root: &Root, live: &Live, active: &str, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    if let Some(tiles) = super::trial::item_tiles(root, live, look, cx) {
        return tiles;
    }
    let state = root.sidebar_view.read(cx);
    let (collapsed, labels, labelled) = (look.collapsed, look.labels, look.labelled());
    let open_page = route_page(&live.route);
    // Each does what it does pressed by the keys too.
    let keyed = |row: SidebarRow, id: String, open: Command| {
        let by_key = open.clone();
        let stop = state.stops.stop(id, cx);
        row.on_click(cx.listener(move |this, _, _, cx| this.open_sidebar_item(open.clone(), cx)))
            .keyed(
                &stop,
                act(cx, move |this, _, cx| this.open_sidebar_item(by_key.clone(), cx)),
            )
    };
    let row = |id: String, label: SharedString, name: &'static str, badge: Option<String>| {
        let current = active == id;
        item_row(look, id, collapsed.then(|| label.clone()))
            .content(lit_icon(name, current))
            .when(labelled, |b| {
                b.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .opacity(labels)
                        .when(current, |b| b.text_color(selected_fg(FOREGROUND())))
                        .child(label),
                )
            })
            .when(!collapsed, |b| {
                // What is out for the machines, on 「設定」 in Gasho Canary, is as its category there has it.
                let out = name == "settings";
                b.when_some(badge, |b, badge| {
                    b.child(if out {
                        tinted_count(badge, alpha(AMBER_400, 0x29), AMBER_200)
                    } else {
                        count(badge)
                    })
                })
            })
    };
    // In the order set, without those hidden in 「その他のツール」 (the trial feature `sidebar-items`).
    let items = items::items(live);
    let page = |item: &items::Item| {
        let id = format!("nav-{}", item.page);
        keyed(
            row(id.clone(), item.label.clone(), item.icon, item.badge.clone()),
            id,
            item.open.clone(),
        )
    };
    let more = (!items.hidden.is_empty()).then(|| {
        more::render(
            more::More {
                items: &items,
                active: active == "nav-more",
                open: state.more_open,
                below: root.sidebar.narrow,
                highlight: state.more_highlight,
                collapsed,
                labelled,
                labels,
            },
            look,
            &state.stops.stop("nav-more", cx),
            cx,
        )
    });
    let shown_reactions = super::reactions::shown(live).then_some(&root.reactions);
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(items.shown.iter().map(page))
        .children(more)
        .child(keyed(
            row(
                "nav-settings".into(),
                i18n::text("sidebar-settings").into(),
                "settings",
                super::trial::settings_badge(live),
            ),
            "nav-settings".into(),
            Command::Go(Route::Settings),
        ))
        // The drawer has no foot: アカウント is the last of its pages, and opens the accounts' screen (gasho-web's on a
        // phone).
        .when(root.sidebar.narrow, |b| {
            let login = super::accounts::needs_login(&live.machines.list, super::accounts::unified());
            b.child(
                row(
                    "nav-accounts".into(),
                    i18n::text("sidebar-accounts").into(),
                    "circle-user-round",
                    None,
                )
                .when(login, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "nav-accounts-login".into())
                            .flex_none()
                            .child(count(i18n::text("sidebar-accounts-login"))),
                    )
                })
                .on_click(cx.listener(|this, _, _, cx| this.pick_page(Route::Accounts, cx))),
            )
        })
        // Folded, the Reactions are a row of their own under the pages (4rtofl/Gasho.Epic#823).
        .when_some(shown_reactions.filter(|_| collapsed), |b, r| {
            b.child(reactions::folded_row(
                live,
                r,
                open_page == Some("automations"),
                look,
                &state.stops.stop("nav-reactions", cx),
                cx,
            ))
        })
        .into_any_element()
}

/// The heading 「Reactions」 and its stack, between the pages and the list's heading. The part that stays has 8 of room at
/// each side, which the heading and the stack have in their own.
fn reactions_section(root: &Root, live: &Live, _: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    let open = route_page(&live.route) == Some("automations");
    div()
        .mx(px(-8.))
        .child(reactions::section(
            live,
            &root.reactions,
            open,
            root.sidebar_view.read(cx),
            root.sidebar.narrow,
            cx,
        ))
        .into_any_element()
}

/// The room between the buttons beside the worktrees' title, and at the right of the last; and a button's side.
const TITLE_GAP: f32 = 4.;
const TITLE_RIGHT: f32 = 12.;
const TITLE_BUTTON: f32 = 24.;

/// The worktrees' title with the buttons beside it, and under it the notice of the last row dropped under another
/// heading that could not be put there. Folded to icons, a line.
fn title(root: &Root, live: &Live, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    if let Some(title) = trial::plugin_list_title(root, live, look, cx) {
        return title;
    }
    let state = root.sidebar_view.read(cx);
    let lists = root.lists(live, cx);
    let list = root.shown_list(live, &lists, cx);
    let collapsed = look.collapsed;
    let heading = (!collapsed).then(|| {
        let title = list.title();
        let filter = state.filter_open.then_some(filter::Filter {
            choices: list.repos,
            narrowed: list.narrowed,
            several: list.several,
            grouping: list.grouping,
            manual_offered: list.manual_offered,
            nested: !state.unnested,
            // The sidebar of a narrow window is the drawer.
            below: root.sidebar.narrow,
            window_height: root.sidebar.window_height,
            highlight: state.filter_highlight,
        });
        title_bar(title.into())
            // Bright while the list is narrowed or grouped, as gasho-web's.
            .child(filter::button(
                !list.narrowed.is_empty() || list.grouping != Grouping::Flat,
                filter_label(list.repos, list.narrowed, list.grouping),
                filter,
                &state.stops.stop("repo-filter", cx),
                cx,
            ))
            .child(trial::repo_button(root, live, usize::from(list.ordered), cx))
            .when(list.ordered, |b| {
                b.child(
                    section_button("order-reset", "list-restart", false, false)
                        .debug_selector(|| "order-reset".into())
                        .tooltip(super::tooltip::text(i18n::text("sidebar-order-reset")))
                        .on_click(cx.listener(|this, _, _, cx| this.reset_order(cx)))
                        .keyed(
                            &state.stops.stop("order-reset", cx),
                            act(cx, |this, _, cx| this.reset_order(cx)),
                        ),
                )
            })
    });
    // gasho-web's section notice (`sidebar.tsx`), only while the worktrees are grouped.
    let refused = (state.move_error.as_ref())
        .filter(|_| list.grouping != Grouping::Flat)
        .map(|(text, _)| text.clone());
    title_frame(heading, trial::plugin_list_notice(root, live, cx), refused)
}

/// The list's title `title`, beside which its buttons go.
fn title_bar(title: SharedString) -> Div {
    div()
        .debug_selector(|| "list-title".into())
        .relative()
        .flex()
        .items_center()
        .gap(px(TITLE_GAP))
        .pt_4()
        .pb_1()
        .pl(px(18.))
        .pr(px(TITLE_RIGHT))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .tw_text_xs()
                .text_color(SUBTLE_FG())
                .child(title),
        )
}

/// The list's `heading` with what it notices under it: why another list cannot show (`failed`), and why what was dropped
/// last could not be put there (`refused`). Folded to icons, there is none: a line.
fn title_frame(heading: Option<Div>, failed: Option<SharedString>, refused: Option<SharedString>) -> AnyElement {
    let notice = |id: &'static str, text: SharedString| {
        div()
            .mt(px(2.))
            .px(px(18.))
            .pb_1()
            .text_size(px(11.))
            .line_height(px(16.))
            .text_color(rgb(SECTION_NOTICE))
            .debug_selector(move || id.into())
            .child(text)
    };
    // The part that stays has 8 of room at each side, which the heading has in its own.
    let frame = div().mx(px(-8.)).flex().flex_col();
    let frame = match heading {
        Some(heading) => frame
            .child(heading)
            .children(failed.map(|text| notice("list-failed", text)))
            .children(refused.map(|text| notice("move-error", text))),
        // gasho-web's `mx-2.5` in the list's `px-2`, which this lies out of.
        None => frame.child(
            div()
                .debug_selector(|| "list-title-divider".into())
                .mx(px(18.))
                .mt_1()
                .mb_2()
                .h(px(1.))
                .bg(SIDEBAR_BORDER()),
        ),
    };
    frame.into_any_element()
}

/// The worktrees, with the categories' headings among them.
fn rows(root: &Root, live: &Live, active: &str, sidebar_look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    if let Some(rows) = trial::plugin_list_rows(root, live, active, sidebar_look, cx) {
        return rows;
    }
    let state = root.sidebar_view.read(cx);
    let lists = root.lists(live, cx);
    let list = root.shown_list(live, &lists, cx);
    let active = active.strip_prefix("worktree-");
    let look = Look {
        active: false,
        collapsed: sidebar_look.collapsed,
        labels: sidebar_look.labels,
        row: sidebar_look,
        // In the drawer, which is drawn over the layer, the rows draw their moving parts themselves.
        over: (!root.sidebar.narrow).then_some(&root.parts.sidebar_motion),
        lit: false,
    };
    let several = live.machines.list.len() > 1;
    let flat = list.grouping == Grouping::Flat;
    let manual = list.grouping == Grouping::Manual;
    let unread = Unread::of(&live.machines);
    let shown = list.shown(|sorted| state.sort.order(sorted));
    let generation = shown.generation;
    // A row at the top with those nested under it, dragged as one in `sorted`, if it can be.
    state.reveal.open_row.set(None);
    let block = |rows: &[Row], sorted: Option<SortList>, look: Look| -> AnyElement {
        let key = list.entries[rows[0].index].key.clone();
        let look = look.raised(
            sorted.as_ref().is_some_and(|sorted| state.sort.raised(sorted, &key)),
            state.sort.dragging(),
        );
        let entry = &list.entries[rows[0].index];
        let body = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(nest(rows, list.entries, look.collapsed, &mut |r| {
                let key = &list.entries[r.index].key;
                let look = Look {
                    active: active == Some(key.as_str()),
                    ..look
                };
                let row = render_row(&list, r, look, several, &unread, state, cx);
                let row = if list.open == Some(key.as_str()) {
                    state.reveal.at_open_row(row)
                } else {
                    row
                };
                keyed_row(state, key, r.parent && !look.collapsed, row, cx)
            }));
        // Under its heading, the repository is lit whole.
        let folder = entry.repo_folder.as_deref().filter(|_| list.grouping != Grouping::Repo);
        let body = trial::lit_repo(state, &entry.machine_id, folder, 0., body);
        match sorted {
            Some(sorted) => sortable(state, sorted, key, generation, true, body, cx),
            None => body.into_any_element(),
        }
    };
    div()
        .id("sidebar-rows")
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        // With the pointer over it, the worktrees keep their order ([`Root::sorting_frame`]).
        .on_hover(cx.listener(|this, over: &bool, _, cx| {
            if this.sidebar_view.read(cx).over_list != *over {
                this.sidebar_view.as_mut(cx).over_list = *over;
            }
        }))
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.focused = None)))
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(touch::across("sidebar-across"))
        .children(
            shown
                .rows
                .iter()
                .map(|rows| block(rows, Some(SortList::Worktrees), look)),
        )
        .when(!flat, |b| {
            b.children(shown.groups.iter().enumerate().map(|(i, (group, rows))| {
                let id = group.id.clone();
                let first = i == 0 && shown.rows.is_empty();
                // As gasho-web's: those of 「手で決めた状態」 as one list with the headings in it; those of another
                // category of more than one row, unfolded, among themselves.
                let sorted = if manual {
                    Some(SortList::Moving)
                } else {
                    (!group.folded && rows.len() > 1).then(|| SortList::Rows(id.clone()))
                };
                let look = look.raised(state.sort.raised(&SortList::Groups, &id), state.sort.dragging());
                let heading = heading::render(group, first, list.entries, live, look, state, cx);
                // Not dragged as a row is, but its place among the rows counts (gasho-web's `movable.heading`).
                let heading = if manual {
                    let id = sorting::heading_id(&id);
                    state
                        .sort
                        .item(SortList::Moving, id, generation, heading)
                        .into_any_element()
                } else {
                    heading
                };
                let body = div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(heading)
                    // The pointer holds the heading: the rows under it, as gasho-web's, are not lit by it.
                    .children(
                        rows.iter()
                            .map(|rows| block(rows, sorted.clone(), Look { lit: false, ..look })),
                    );
                let body = match &group.repo {
                    Some((machine, folder)) if list.grouping == Grouping::Repo => {
                        trial::lit_repo(state, machine, Some(folder), heading::ABOVE, body)
                    }
                    _ => body,
                };
                sortable(state, SortList::Groups, id, generation, false, body, cx)
            }))
        })
        .children(trial::no_repos(live, look.collapsed, cx))
        .child(state.reveal.open_in_view(list.open, &state.list_scroll))
        .children(trial::lit_repo_in_view(state, &state.list_scroll))
        .into_any_element()
}

/// How high the sidebar's header is.
const HEADER: f32 = 56.;
/// The space at the left and right of the sidebar's header, which holds [`logo`].
const HEADER_PADDING: f32 = 18.;

/// The logo at the top of the sidebar; folded, the glyph alone. While the window has the app's titlebar, the window
/// is dragged by it, from all of the header's row, past the header's padding.
fn logo(collapsed: bool) -> impl IntoElement {
    let row = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .debug_selector(|| "sidebar-logo".into())
                .flex_none()
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .debug_selector(|| "sidebar-logo-glyph".into())
                        .text_size(px(18.))
                        .line_height(px(18.))
                        .child("🙏"),
                ),
        )
        .when(!collapsed, |b| {
            b.child(div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child("Gasho"))
        });
    if window_controls::shown() {
        window_controls::drags(
            row.flex_1().h_full().mx(px(-HEADER_PADDING)).px(px(HEADER_PADDING)),
            "sidebar-drag",
        )
    } else {
        row
    }
}

/// The sidebar's header on macOS, `lights` higher: a row for the window's three buttons
/// ([`super::traffic_lights`]), and the logo's row under it, as high as it is alone, or nothing where the settings take
/// the sidebar. The window is dragged by both.
fn header_under_lights(lights: f32, logo_row: Option<bool>) -> Div {
    div()
        .flex_1()
        .h_full()
        .mx(px(-HEADER_PADDING))
        .flex()
        .flex_col()
        .child(super::traffic_lights::row("traffic-lights-row", lights))
        .children(logo_row.map(|collapsed| {
            window_controls::drags(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .px(px(HEADER_PADDING))
                    .child(logo(collapsed)),
                "sidebar-drag",
            )
        }))
}

/// What egpui's foot is high with nothing in it: its line, and its padding.
const FOOT_ROOM: f32 = 17.;

/// The id of the button the foot holds.
const FOOT: &str = "sidebar-accounts";

/// What the foot holds: gasho-web's foot holds the アカウント button alone (the sidebar folds with ⌘B and ⌘K's palette),
/// its name beside it while the sidebar is folded, and `tip` is that.
fn accounts_button(
    entity: Entity<Root>,
    collapsed: bool,
    open: bool,
    login: bool,
    at: Rc<Cell<Option<Bounds<Pixels>>>>,
    tip: Option<AnyElement>,
    stop: &Stop,
) -> AnyElement {
    let hovered = entity.clone();
    let toggle = move |cx: &mut App| {
        entity.update(cx, |this, cx| {
            this.sidebar_view.as_mut(cx).tip.go();
            this.toggle_accounts(cx);
        });
    };
    let by_key = toggle.clone();
    div()
        .child(
            button_row(FOOT, open)
                .debug_selector(|| FOOT.into())
                .relative()
                .child(
                    canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                        .absolute()
                        .inset_0(),
                )
                // gasho-web's `AccountsButton`: not while its menu is open.
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |over: &bool, _, cx| {
                    let over = *over;
                    hovered.update(cx, |this, cx| {
                        let tip = &mut this.sidebar_view.as_mut(cx).tip;
                        if over && collapsed && !open {
                            tip.show(Some(i18n::text("sidebar-accounts").into()), tip.accounts.get());
                        } else {
                            tip.go();
                        }
                    });
                })
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .size(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(row_icon("circle-user-round", open))
                        .when(login, |b| {
                            // At the slot's corner (`-top-0.5 -right-0.5`), in a ring of the sidebar's ground
                            // (`ring-2`).
                            b.child(
                                div()
                                    .debug_selector(|| "accounts-dot".into())
                                    .absolute()
                                    .top(px(-2. - 2.))
                                    .right(px(-2. - 2.))
                                    .p(px(2.))
                                    .rounded_full()
                                    .bg(SIDEBAR_BG())
                                    .child(dot(AMBER)),
                            )
                        }),
                )
                .when(!collapsed, |b| b.child(i18n::text("sidebar-accounts")))
                .on_click(move |_, _, cx| toggle(cx))
                .keyed(stop, move |_, cx| by_key(cx)),
        )
        .children(tip)
        .into_any_element()
}

/// The sidebar: egpui's, with the rows Gasho draws in its sections (the pages, the Reactions, the worktrees and their
/// headings; while the settings are open in categories, those). `accounts_open`: the accounts' screen is open.
pub fn render(root: &Root, live: &Live, accounts_open: bool, cx: &mut Context<Root>) -> Sidebar {
    let state = root.sidebar_view.read(cx);
    let entity = cx.entity();
    let page = root.settings_drawn(live, root.settings.read(cx), cx);
    let in_settings = settings::replaces_list(&page);
    let lists = root.lists(live, cx);
    let place = &root.sidebar;
    let collapsed = place.collapsed && !place.narrow;
    let mut sections = Vec::new();
    let active = if in_settings {
        sections.push(section(&entity, true, |root, live, look, cx| {
            settings::sidebar_top(&root.settings_drawn(live, root.settings.read(cx), cx), look, cx)
        }));
        let active = settings::open_row(&page).unwrap_or_default();
        let category = active.clone();
        sections.push(section(&entity, false, move |root, live, look, cx| {
            settings::sidebar_list(
                &root.settings_drawn(live, root.settings.read(cx), cx),
                &category,
                look,
                cx,
            )
        }));
        active
    } else {
        let active = trial::plugin_row_id(root, live, cx)
            .unwrap_or_else(|| active_id(live, lists.open.as_deref(), trial::shows_item_tiles(root, cx)));
        let page = active.clone();
        sections.push(section(&entity, true, move |root, live, look, cx| {
            pages(root, live, &page, look, cx)
        }));
        if super::reactions::shown(live) && !collapsed {
            sections.push(section(&entity, true, reactions_section));
        }
        sections.push(section(&entity, true, title));
        let row = active.clone();
        sections.push(section(&entity, false, move |root, live, look, cx| {
            rows(root, live, &row, look, cx)
        }));
        active
    };
    let width = place.drawn_width;
    let login = super::accounts::needs_login(&live.machines.list, super::accounts::unified());
    let (tip, at) = (state.tip.render(), state.tip.accounts.clone());
    let foot = state.stops.stop(FOOT, cx);
    // egpui draws the drawer from the window's top to its foot: what a device used by touch does not show of them is
    // kept free, by its header and its foot.
    let hidden = if place.narrow {
        touch::hidden()
    } else {
        Default::default()
    };
    // On macOS, the row of the window's three buttons, over the logo.
    let lights = super::traffic_lights::sidebar_row();
    let over = lights.unwrap_or(0.);
    let sidebar = Sidebar::new("sidebar")
        .collapsed(place.collapsed)
        .mobile_open(place.drawer)
        .on_mobile_open_change(cx.listener(|this, open: &bool, _, cx| {
            if *open {
                this.open_drawer(cx);
            } else {
                this.close_drawer(cx);
            }
        }))
        // [`Root`] moves the width, for the page beside to follow it.
        .width_follows(true)
        // Not while a row is dragged, as gasho-web's: no ground, tip or brighter text under the pointer. Nor where a
        // finger was: egpui's lights it as it is drawn next, and the finger is gone by then ([`touch::unlight`]).
        .hover_enabled(!state.sort.dragging() && !touch::on())
        .scroll_handle(&state.list_scroll)
        .sections(sections)
        .active_id(active)
        .metrics(move |m| {
            m.expanded_width = width;
            m.collapsed_width = width;
            m.header_height = match f32::from(hidden.top) + over {
                top if in_settings && top > 0. => top,
                top => HEADER + top,
            };
            m.header_padding_x = Some(HEADER_PADDING);
            m.radius = Some(RADIUS_LG);
            m.radius_small = Some(RADIUS_MD);
            m.color_fade = SidebarTween::tailwind(0.001);
            m.fade = SidebarTween::new(0.15, Easing::EASE_OUT);
            m.tip = SidebarTween::new(0.12, Easing::EASE_OUT);
            m.tip_slide = Some(Easing::EASE_IN_OUT);
            // A finger's move scrolls, and drags nothing. A tap is let go before the drawer, pressed, listens for it:
            // the drawer would go on following the pointer.
            m.drawer_drag = !touch::on();
            m.drawer_closes_on_press = true;
            m.tabular_nums = true;
            m.drawer_footer = hidden.bottom > px(0.);
            m.window_keys = false;
            m.collapse_button = false;
            // The settings' categories scroll under their title and search box, with nothing cast on them.
            m.scroll_edge = !in_settings;
            m.list_min_height = (!in_settings).then_some(LIST_MIN);
            m.pinned_padding_bottom = 0.;
            m.list_padding_top = if in_settings { 0. } else { 2. };
            // A settings' category a key brought the focus to has `focus_ring`'s ring (2px, outside the row), and not
            // egpui's line outside that.
            m.focus_indicator = false;
        })
        .colors(|c| {
            c.background = SIDEBAR_BG().into();
            c.border = SIDEBAR_BORDER().into();
            c.primary = FOREGROUND().into();
            c.muted = row_text().into();
            c.hover_background = row_hover_bg(row_hover()).into();
            c.active_background = selected_bg(SECONDARY()).into();
            c.badge_background = SECONDARY().into();
            c.title = SUBTLE_FG().into();
            c.faint = SUBTLE_FG().into();
            c.badge_text = NEUTRAL_300().into();
            c.scrim = scrim().into();
            c.scroll_edge_line = overlay(0x12).into();
            c.scroll_edge_shadow = shadow(alpha(0x000000, 0x40));
            c.ring = alpha(RING(), 0x80).into();
        })
        .selectors(|s| {
            s.pinned = Some("sidebar-fixed".into());
            s.area = Some("sidebar-list".into());
            s.list = Some("worktrees".into());
            s.scroll_edge = Some("sidebar-scrolled".into());
            s.tip = Some("sidebar-tip".into());
            s.drawer = Some("drawer".into());
            s.backdrop = Some("drawer-backdrop".into());
            s.hover = Some("sidebar-hover".into());
            s.active = Some("sidebar-active".into());
        })
        .tip_face(|label| {
            #[cfg(all(test, target_os = "linux"))]
            tests::TIP_SAID.with(|said| said.borrow_mut().push(label.to_string()));
            super::tooltip::face(label.clone()).into_any_element()
        })
        .footer_with(move |look, _, _| {
            if hidden.bottom > px(0.) {
                // Its line and its room above and below are egpui's.
                return div().h((hidden.bottom - px(FOOT_ROOM)).max(px(0.))).into_any_element();
            }
            accounts_button(entity, look.collapsed, accounts_open, login, at, tip, &foot)
        });
    if let Some(lights) = lights {
        return sidebar.header(move |collapsed| header_under_lights(lights, (!in_settings).then_some(collapsed)));
    }
    match (in_settings, hidden.top > px(0.)) {
        (false, false) => sidebar.header(logo),
        (false, true) => sidebar.header(move |collapsed| div().w_full().pt(hidden.top).child(logo(collapsed))),
        (true, false) => sidebar,
        (true, true) => sidebar.header(|_| div()),
    }
}

/// What the top bar shows beside the button that opens the sidebar, as gasho-web's on a phone.
pub enum TopBar {
    Logo,
    /// The session on the page: its name and its state (none is said while it waits for an answer or is offline), and,
    /// at the bar's right, the header's toggle.
    Session {
        name: SharedString,
        state: Option<AnyElement>,
        /// None where the header is always there.
        toggle: Option<AnyElement>,
    },
    /// The heading of the panel that takes the page's place ([`super::dock_panel::Heading::in_top_bar`]). One a plugin
    /// gives its panel `grows`: it may go on in the next line.
    Panel {
        heading: AnyElement,
        grows: bool,
    },
}

/// The bar over the page while the window is narrow, as gasho-web's on a phone (`md:hidden`): the button that opens the
/// sidebar over the page, what `shows`, and 「再接続中…」 while the connection is down (`connected`: up). While the
/// window has the app's titlebar, the window's buttons are at its right, and it drags the window where nothing is
/// pressed.
pub fn render_top_bar(connected: bool, shows: TopBar, stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
    // On macOS the window's three buttons are at its left, and it drags the window as on Windows.
    let lights = super::traffic_lights::over_window();
    let controls = window_controls::places();
    let trigger =
            // `dark:text-neutral-400 transition-colors dark:hover:bg-neutral-800 dark:hover:text-white`.
            SidebarTrigger::new("sidebar-open")
                .selector("sidebar-open")
                .flex_none()
                .rounded(px(RADIUS_LG))
                .colors(|c| {
                    c.muted = row_text().into();
                    c.primary = overlay(0xff).into();
                    c.hover_background = SECONDARY().into();
                })
                .icon(|size, color| icon("panel-left", f32::from(size), color).into_any_element())
                .on_click(cx.listener(|this, _, _, cx| this.open_drawer(cx)));
    // egpui's keeps the focus of its button to itself: what is around it tells that it has the keys.
    let around = stops
        .stop("sidebar-open", cx)
        .around(div().id("sidebar-opener"))
        .flex_none();
    let trigger = on_keys(around, BUTTON_KEYS, act(cx, |this, _, cx| this.open_drawer(cx))).child(trigger);
    let grows = matches!(shows, TopBar::Panel { grows: true, .. });
    let bar = div()
        .debug_selector(|| "top-bar".into())
        .relative()
        // Around the button that opens the sidebar, 36px high, and over the line under it, it is as high with one line.
        .when_else(grows, |b| b.min_h(px(TOP_BAR)).py(px(5.5)), |b| b.h(px(TOP_BAR)))
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        // The bar ends where the buttons begin.
        .when(window_controls::shown(), |b| b.pr(px(window_controls::WIDTH + 12.)))
        .when(lights, |b| b.pl(px(super::traffic_lights::ROOM)))
        .border_b_1()
        .border_color(SIDEBAR_BORDER())
        .when(controls, |b| {
            b.child(window_controls::drags(div().absolute().inset_0(), "top-bar-drag"))
        })
        .map(|b| {
            if controls {
                b.child(window_controls::holds(div().flex_none()).child(trigger))
            } else {
                b.child(trigger)
            }
        });
    let (bar, toggle) = match shows {
        TopBar::Logo => (
            bar.child(
                div()
                    .debug_selector(|| "top-bar-logo".into())
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("🙏")
                    .child("Gasho"),
            ),
            None,
        ),
        TopBar::Session { name, state, toggle } => (
            bar.child(
                div()
                    .debug_selector(|| "top-bar-name".into())
                    .min_w_0()
                    .truncate()
                    .tw_text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name),
            )
            .children(state.map(|state| div().debug_selector(|| "top-bar-state".into()).flex_none().child(state))),
            toggle,
        ),
        TopBar::Panel { heading, .. } => (bar.child(heading), None),
    };
    // gasho-web shows the connection in a session's footer, and here only while it is down.
    bar.when(!connected, |b| {
        b.child(
            div()
                .debug_selector(|| "top-bar-reconnecting".into())
                .ml_auto()
                .flex_none()
                .tw_text_xs()
                .text_color(DESTRUCTIVE())
                .child(i18n::text("sidebar-reconnecting")),
        )
    })
    .children(toggle.map(|toggle| {
        window_controls::holds(div())
            .flex_none()
            .mr(px(-4.))
            .when(connected, |b| b.ml_auto())
            .child(toggle)
    }))
}

/// Which page of the sidebar a route is, if one.
fn route_page(route: &Route) -> Option<&'static str> {
    match route {
        Route::Home => Some("home"),
        Route::Devices => Some("devices"),
        Route::Plugins => Some("plugins"),
        Route::Automations => Some("automations"),
        Route::Settings => Some("settings"),
        Route::Accounts => Some("accounts"),
        Route::Session { .. } | Route::Worktree { .. } | Route::PluginTab { .. } => None,
        Route::JustChat => Some("chat"),
        #[cfg(feature = "canary")]
        Route::Plugin(place) => super::plugin_view::pages::sidebar_page(place),
    }
}

/// A row of the sidebar: 36 high, its icon in a 20 square, the open one's text brighter. Folded, it keeps its
/// padding, and the icon stays where it was, as the sidebar narrows.
/// The group a row of the sidebar is: its icons light up with its text under the pointer.
pub(super) const ROW: &str = "sidebar-row";
const ROW_HEIGHT: f32 = 36.;

fn nav_row(id: impl Into<ElementId>, active: bool) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .hover_group(ROW)
        .min_h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .gap_3()
        .px(px(10.))
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .text_color(rgb(if active { selected_fg(FOREGROUND()) } else { row_text() }))
}

/// A row of the sidebar's top or foot.
pub(super) fn button_row(id: impl Into<ElementId>, active: bool) -> Hovered<Stateful<Div>> {
    nav_row(id, active)
        .when(active, |b| b.bg(selected_bg(row_hover())))
        .hover_now(move |b| {
            if !active {
                b.bg(row_hover_bg(row_hover())).text_color(FOREGROUND())
            } else {
                b
            }
        })
}

/// A row of the sidebar that egpui's grounds glide to, `id`, with `tip` beside it under the pointer while the sidebar is
/// folded, or if it tells something besides. It takes no focus of its own: Tab comes to it by its
/// [`KeyedExt`].
pub(super) fn item_row(look: &SidebarLook, id: impl Into<SharedString>, tip: Option<SharedString>) -> SidebarRow {
    let id = id.into();
    SidebarRow::new(look, id.clone())
        .selector(id)
        .tip(tip)
        .focusable(false)
        .rounded(px(RADIUS_LG))
}

/// gasho-web's sidebar tooltip (`tip`): 10 to the right of the row the pointer came over and level with its middle,
/// with the row's name while the sidebar is folded to its icons, or what the row tells besides while it is open (the
/// branch of a worktree that has a name). It stays where it showed until the pointer comes over another row, or leaves
/// the list. It comes in from 4 to its left in 120ms, moves from row to row at once, and fades out in 120ms.
#[derive(Default)]
pub struct Tip {
    /// What it says, and the row it is beside, where it was laid out.
    shown: Option<(SharedString, Bounds<Pixels>)>,
    /// The same, while it fades out, and how many have gone (a fade of its own each).
    leaving: Option<(SharedString, Bounds<Pixels>, usize)>,
    gone: usize,
    /// Where the アカウント button was laid out, which tells its name while the sidebar is folded.
    accounts: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// framer-motion's `{ duration: 0.12 }` of gasho-web's tooltip.
const TIP: Duration = Duration::from_millis(120);

impl Tip {
    /// The pointer came over a row laid out at `row`, which tells `label`, or nothing.
    pub(super) fn show(&mut self, label: Option<SharedString>, row: Option<Bounds<Pixels>>) {
        match label.zip(row) {
            Some(shown) => {
                self.shown = Some(shown);
                self.leaving = None;
            }
            None => self.go(),
        }
    }

    /// It fades out: the pointer left the list, a row is dragged, or the sidebar folds or unfolds.
    pub(super) fn go(&mut self) {
        if let Some((label, bounds)) = self.shown.take() {
            self.gone += 1;
            self.leaving = Some((label, bounds, self.gone));
        }
    }

    fn render(&self) -> Option<AnyElement> {
        let placed = |bounds: Bounds<Pixels>, face: AnyElement| {
            deferred(
                anchored()
                    .position(point(bounds.right() + px(10.), bounds.center().y))
                    .anchor(Anchor::LeftCenter)
                    .child(face),
            )
            .into_any_element()
        };
        if let Some((label, bounds)) = &self.shown {
            // Of one id while it shows: from row to row, it does not come in again.
            let face = super::tooltip::face(label.clone()).relative().with_animation(
                "sidebar-tip",
                Animation::new(TIP),
                |face, t| {
                    face.opacity(ease::FRAMER_EASE_OUT.at(t))
                        .left(px(-4. * (1. - ease::FRAMER_EASE_IN_OUT.at(t))))
                },
            );
            return Some(placed(*bounds, face.into_any_element()));
        }
        let (label, bounds, gone) = self.leaving.as_ref()?;
        let face = super::tooltip::face(label.clone()).with_animation(
            ("sidebar-tip-leaving", *gone),
            Animation::new(TIP),
            |face, t| face.opacity(1. - ease::FRAMER_EASE_OUT.at(t)),
        );
        Some(placed(*bounds, face.into_any_element()))
    }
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
fn count(label: impl Into<SharedString>) -> AnyElement {
    tinted_count(label, SECONDARY(), NEUTRAL_300())
}

/// [`row_badge`]'s words, on red where they are of an error.
#[cfg(feature = "canary")]
fn row_count(badge: Cow<'static, str>) -> AnyElement {
    if badge == i18n::text(FAILED) {
        tinted_count(badge, alpha(RED_500, 0x38), RED_200)
    } else {
        count(badge)
    }
}

fn failed_row_badge(entry: &WorktreeEntry, failures: Vec<SidebarFailure>, cx: &Context<Root>) -> AnyElement {
    let tip = failed_badge_tip(&failures).expect("a failure badge has a session");
    let newest = failures.into_iter().next().expect("a failure badge has a session");
    let id = format!("worktree-failed-{}", entry.key);
    div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id)
        .flex_none()
        .cursor_pointer()
        .child(tinted_count(i18n::text(FAILED), alpha(RED_500, 0x38), RED_200))
        .tooltip(super::tooltip::text(tip))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            if !this.sidebar_view.read(cx).sort.swallows_click() {
                this.close_drawer(cx);
                this.open_session(&newest.machine_id, &newest.session_id, cx);
            }
        }))
        .into_any_element()
}

fn tinted_count(label: impl Into<SharedString>, ground: Rgba, color: impl Tint) -> AnyElement {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(RADIUS_MD))
        .bg(ground)
        .text_size(px(11.))
        .tabular_nums()
        .text_color(color.tint())
        .child(label.into())
        .with_animation("badge", BADGE.animation(), |badge, opacity| badge.opacity(opacity))
        .into_any_element()
}

/// A button at the right of a section's title (gasho-web's `SECTION_BUTTON`): its icon bright while it is `on`, and
/// under the pointer, on a ground that comes in, unless `still`, as gasho-web's while its menu is open (Radix's modal
/// menu leaves the page out of the pointer's reach).
pub(super) fn section_button(
    id: &'static str,
    name: &'static str,
    on: bool,
    still: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id(id)
        .flex_none()
        .size(px(TITLE_BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .child(
            icon(name, 16., rgb(if on { FOREGROUND() } else { SUBTLE_FG() }))
                .group_hover_now(id, move |b| if still { b } else { b.text_color(FOREGROUND()) }),
        )
        .hover_colors(HoverColors::default().bg(
            alpha(SECONDARY(), 0),
            if still { alpha(SECONDARY(), 0) } else { SECONDARY() },
        ))
        .hover_group(id)
}

fn status_color(status: WorktreeStatus) -> gpui::Rgba {
    match status {
        WorktreeStatus::Waiting | WorktreeStatus::Busy => rgb(AMBER),
        WorktreeStatus::Idle => rgb(EMERALD),
        WorktreeStatus::Unknown => UNKNOWN_DOT(),
        WorktreeStatus::None => NEUTRAL_DOT(),
    }
}

/// Whether a worktree's dot pings: while its most pressing session works or waits (gasho-web's `StatusDot`).
fn status_ping(status: WorktreeStatus) -> Ping {
    Ping::if_working(matches!(status, WorktreeStatus::Busy | WorktreeStatus::Waiting))
}

/// A worktree's dot: that of its most pressing session, which pings while it works or waits, and a bell in its place
/// while one of its sessions has a notification not read yet (gasho-web's `worktreeDot`). With all its sessions at rest
/// and one an error stopped, the mark of an error: the row's badge says so also beside a bell or another that works.
pub(super) fn worktree_dot(entry: &WorktreeEntry, unread: &Unread) -> StatusDot {
    worktree_mark(entry, unread, unread.machines.has_sidebar_failure_in(entry))
}

pub(super) fn worktree_mark(entry: &WorktreeEntry, unread: &Unread, failed: bool) -> StatusDot {
    let not_read = (entry.sessions.iter()).any(|s| unread.has(&entry.machine_id, &s.session_id));
    match row_mark(entry, not_read, failed) {
        RowMark::Bell => StatusDot::Bell,
        RowMark::Failed => StatusDot::Failed,
        RowMark::Status(status) => StatusDot::Dot {
            color: status_color(status),
            ping: status_ping(status),
        },
    }
}

impl SidebarView {
    /// Brings the control that has the focus into view: one of the list in it, and one of the part that stays where that
    /// scrolls with the list, from the header down ([`LIST_MIN`]). The foot is always in view.
    pub(super) fn reveal_focused(&self, window: &Window, cx: &App) {
        let Some(stop) = self.stops.focused_stop(window) else {
            return;
        };
        let as_one = self.list_scroll.bounds().top() <= px(HEADER);
        if !stop.within.is_empty() || as_one && stop.focus != self.stops.get(FOOT, cx) {
            tab_stops::reveal(stop.bounds(), [&self.list_scroll]);
        }
    }
}

/// The worktree `key`'s `row` with what gives it the keys, and, when it folds those nested under it (`folds`), what gives
/// them to the mark that does: over the row itself, which is drawn only while it is in view.
fn keyed_row(state: &SidebarView, key: &str, folds: bool, row: AnyElement, cx: &Context<Root>) -> AnyElement {
    let stop = |id: String| state.stops.stop_in(id, &state.list_scroll, cx);
    let (open, fold) = (key.to_owned(), key.to_owned());
    let row_stop = stop(format!("worktree-{key}"));
    div()
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_LG))
        .child(row_stop.holder(BUTTON_KEYS, act(cx, move |this, _, cx| this.pick_worktree(&open, cx))))
        .child(row)
        .when(folds, |b| {
            b.child(stop(fold_id(key)).holder(
                BUTTON_KEYS,
                act(cx, move |this, _, cx| this.toggle_fold_worktree(&fold, cx)),
            ))
        })
        .focus_ring(Some(&row_stop.focus))
        .into_any_element()
}

/// The id of the mark that folds those nested under the worktree `key`.
fn fold_id(key: &str) -> String {
    format!("fold-{key}")
}

fn render_row(
    list: &List,
    row: &Row,
    look: Look,
    several: bool,
    unread: &Unread,
    state: &SidebarView,
    cx: &Context<Root>,
) -> AnyElement {
    let entry = &list.entries[row.index];
    let failures = unread.machines.sidebar_failures_in(entry);
    let style = RowStyle {
        open: list.open == Some(entry.key.as_str()),
        selected: list.selection.contains(&entry.key),
        removing: list.removals.removing(&entry.key),
        dot: worktree_mark(entry, unread, !failures.is_empty()),
        failures,
        several,
        grouping: list.grouping,
        fold: (row.parent && !look.collapsed)
            .then(|| state.stops.stop_in(fold_id(&entry.key), &state.list_scroll, cx).focus),
    };
    // Sorting and keyboard navigation need every row's bounds. The sliding highlight also needs the open
    // row's contents, even before it scrolls into view.
    if style.open {
        return row_body(entry, row, look, style, cx);
    }
    let described = list.grouping != Grouping::Repo
        && (entry.repo.as_ref().is_some_and(|r| !r.is_empty())
            || several && (entry.repo.is_some() || !entry.machine_name.is_empty()));
    let entries = list.entries.clone();
    let row = row.clone();
    let over = look.over.cloned();
    let (collapsed, labels, active, lit, sidebar_look) =
        (look.collapsed, look.labels, look.active, look.lit, look.row.clone());
    let root = cx.entity();
    canvas(
        move |bounds, window, cx| {
            if !window.content_mask().bounds.intersects(&bounds) {
                return None;
            }
            let mut body = root.update(cx, |_, cx| {
                let look = Look {
                    active,
                    collapsed,
                    labels,
                    row: &sidebar_look,
                    over: over.as_ref(),
                    lit,
                };
                row_body(&entries[row.index], &row, look, style, cx)
            });
            body.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
            Some(body)
        },
        |_, body, window, cx| {
            if let Some(mut body) = body {
                body.paint(window, cx);
            }
        },
    )
    .flex_none()
    .h(px(if described { 44. } else { ROW_HEIGHT }))
    .into_any_element()
}

struct RowStyle {
    open: bool,
    selected: bool,
    removing: bool,
    failures: Vec<SidebarFailure>,
    dot: StatusDot,
    several: bool,
    grouping: Grouping,
    /// The focus of the mark that folds those nested under it, where it has one.
    fold: Option<FocusHandle>,
}

fn row_body(entry: &WorktreeEntry, row: &Row, look: Look, style: RowStyle, cx: &Context<Root>) -> AnyElement {
    let collapsed = look.collapsed;
    let RowStyle {
        selected,
        removing,
        failures,
        dot,
        several,
        grouping,
        fold: fold_focus,
        ..
    } = style;
    let description = row_description(entry, grouping, several);
    let badge = row_badge(entry, row.hidden_waiting, false, removing);
    let shows_failure = !collapsed && badge.is_none() && !failures.is_empty();
    let key = entry.key.clone();
    let (menu_key, held_key) = (key.clone(), key.clone());
    let id = SharedString::from(format!("worktree-{}", entry.key));
    // Folded, its name and its line; open, the branch of one that has a name (gasho-web's `worktreeOrigin`).
    let mut tip = row_tip(entry, description.as_deref(), collapsed);
    // Keep the branch tip on the label alone while the badge has its own tooltip.
    let branch = if shows_failure { tip.take() } else { None };
    let button = item_row(look.row, id, tip.map(Into::into))
        .lit(look.lit)
        .py_1()
        // Folded too, as gasho-web's description fades out where it stays (`min-h-9 py-1`).
        .when(description.is_some(), |b| b.min_h(px(44.)))
        .when(selected, |b| {
            b.relative().child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(RADIUS_LG))
                    .bg(overlay(SELECTED_BG))
                    .border_1()
                    .border_color(overlay(SELECTED_RING)),
            )
        })
        .child(slot(status_dot(
            SharedString::from(format!("sidebar-ping-{}", entry.key)),
            dot,
            10.,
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
                    .child(
                        div()
                            .id(SharedString::from(format!("worktree-label-{}", entry.key)))
                            .truncate()
                            .when(look.active, |b| b.text_color(selected_fg(FOREGROUND())))
                            .child(entry.title().to_owned())
                            .when_some(branch, |label, branch| label.tooltip(super::tooltip::text(branch))),
                    )
                    .when_some(description, |b, description| {
                        b.child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(if look.active {
                                    selected_subtle_fg(SUBTLE_ON_GRAY())
                                } else {
                                    SUBTLE_ON_GRAY()
                                })
                                .child(description),
                        )
                    }),
            )
        })
        .when(shows_failure, |b| b.child(failed_row_badge(entry, failures, cx)))
        .when(!collapsed, |b| b.when_some(badge, |b, badge| b.child(count(badge))))
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            if this.sidebar_view.read(cx).sort.swallows_click() {
                // The release of a row dragged, which opens nothing.
            } else if event.modifiers().shift {
                this.select_worktrees_to(&key, cx);
                // The keys come to the sidebar, as to Web's row pressed: Esc lets the rows go.
                window.focus(&this.focus, cx);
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
    // gasho-web's mark that folds those nested under it: `absolute -left-1 top-1/2 h-6 w-4 -translate-y-1/2`.
    let fold = row.parent.then(|| {
        let key = entry.key.clone();
        div()
            .absolute()
            .left(px(-4.))
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .child(
                div()
                    .id(SharedString::from(fold_id(&entry.key)))
                    .debug_selector({
                        let key = entry.key.clone();
                        move || fold_id(&key)
                    })
                    .w(px(16.))
                    .h(px(24.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover_group(FOLD)
                    .child(fold_chevron(row.folded))
                    .tooltip(super::tooltip::text(i18n::text(if row.folded {
                        "sidebar-worktree-unfold"
                    } else {
                        "sidebar-worktree-fold"
                    })))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.sidebar_view.read(cx).sort.swallows_click() {
                            this.toggle_fold_worktree(&key, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .focus_ring(fold_focus.as_ref()),
            )
    });
    touch::held(
        div().relative().child(button).children(fold),
        cx.listener(move |this, at: &Point<Pixels>, _, cx| this.open_worktree_menu(&held_key, *at, cx)),
    )
    .into_any_element()
}

/// `rows`, each nested under the last one less deep before it, as gasho-web's items: those nested under one are in a
/// box one step in under it, joined to it by the box's line (`ml-[19px] mt-0.5 border-l pl-1 space-y-0.5`), which
/// runs on past the rows nested deeper; folded to icons, the box is only its gaps (`pt-0.5`).
fn nest(
    rows: &[Row],
    entries: &[WorktreeEntry],
    collapsed: bool,
    row: &mut impl FnMut(&Row) -> AnyElement,
) -> Vec<AnyElement> {
    let mut items = Vec::new();
    let mut rest = rows;
    while let Some((first, after)) = rest.split_first() {
        let under = after.iter().take_while(|r| r.depth > first.depth).count();
        let item = row(first);
        items.push(if under == 0 {
            item
        } else {
            let nested = div()
                .debug_selector({
                    let key = entries[first.index].key.clone();
                    move || format!("nested-{key}")
                })
                .flex()
                .flex_col()
                .gap(px(2.))
                .when(!collapsed, |b| {
                    b.ml(px(19.)).pl_1().border_l_1().border_color(SIDEBAR_BORDER())
                })
                .children(nest(&after[..under], entries, collapsed, row));
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(item)
                .child(nested)
                .into_any_element()
        });
        rest = &after[under..];
    }
    items
}

#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use gasho_gpui::config;
    use gasho_gpui::state::{CommandResult, MachineInfo, SessionStatus, not_connected};
    use gasho_gpui::worktree::{self, grouping};
    use gasho_gpui::ws;
    use gpui::{Entity, Keystroke, MouseMoveEvent, Point, point};

    use gasho_gpui::worktree::Renamed;

    use super::super::dialogs::{Asked, Dialog, Menu, OpenMenu, plan_names};
    use super::super::key_actions::StepWorktree;
    use super::super::key_bindings::{KeyBindings, Stage};
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{NAMES_SEARCH, Screen, SidePanel};
    use super::*;
    use crate::ui::resize_edge::Pane;

    thread_local! {
        /// What egpui's tooltip said since [`said`] last asked, as [`Sidebar::tip_face`] drew it.
        pub(in crate::ui) static TIP_SAID: RefCell<Vec<String>> = RefCell::default();
    }

    impl Root {
        fn sidebar_entries(&self, live: &Live, narrowed: &HashSet<String>, cx: &App) -> Arc<Vec<WorktreeEntry>> {
            self.sidebar_input(live, cx).entries(narrowed)
        }

        fn sidebar_rows(
            &self,
            live: &Live,
            entries: &[WorktreeEntry],
            open: Option<&str>,
            cx: &App,
        ) -> (Vec<Row>, Vec<Group>) {
            self.sidebar_input(live, cx).rows(entries, open)
        }

        fn has_order(&self, grouping: Grouping, cx: &App) -> bool {
            self.sidebar_view.read(cx).dragged().has_order(grouping)
        }
    }

    /// The paths of the rows of each category of the sidebar as it shows now, by the category's id.
    fn shown_groups(root: &Root, cx: &App) -> Vec<(String, Vec<String>)> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let entries = root.sidebar_entries(live, &root.narrowed(live, cx), cx);
        let (rows, groups) = root.sidebar_rows(live, &entries, None, cx);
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
                    {"sessionId": "sa", "managed": true, "cwd": "/a", "status": "idle", "lastActivityAt": 300.0, "github": {"owner": "o", "name": "ra"}},
                    {"sessionId": "sb", "managed": true, "cwd": "/b", "status": "idle", "lastActivityAt": 200.0, "github": {"owner": "o", "name": "rb"}},
                    {"sessionId": "sc", "managed": true, "cwd": "/c", "status": "idle", "lastActivityAt": 100.0, "github": {"owner": "o", "name": "rb"}}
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

    fn moving_ids(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|&k| k.to_owned()).collect()
    }

    /// The order of [`SortList::Moving`] with the rows `keys` under each heading.
    fn moving(groups: &[(&str, &[&str])]) -> Vec<String> {
        groups
            .iter()
            .flat_map(|(id, keys)| std::iter::once(format!("\u{1e}heading\u{1e}{id}")).chain(moving_ids(keys)))
            .collect()
    }

    fn order(root: &Root, cx: &App) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.arranged(live, cx).into_iter().map(|e| e.path).collect()
    }

    #[test]
    fn the_sidebar_opens_as_it_was_left_with_its_width_within_bounds_and_unfolded() {
        gpui_platform::headless().run(|cx| {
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
                root.update(cx, |root, cx| {
                    root.restore_sidebar(kept, cx);
                    assert_eq!(root.sidebar.width, opened, "{width:?}");
                    assert!(
                        !root.sidebar.collapsed,
                        "folded in a file written before, it opens unfolded"
                    );
                    assert_eq!(root.sidebar_view.read(cx).repos, ["ra".to_owned()].into());
                    assert_eq!(root.sidebar_view.read(cx).order, ["k2", "k1"]);
                    assert_eq!(root.sidebar_view.read(cx).folded, ["k1".to_owned()].into());
                    assert_eq!(root.last_opened.get("k1").map(String::as_str), Some("s1"));
                    assert_eq!(root.selected.as_deref(), Some("k1"));
                });
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_file_without_the_sidebar_opens_it_as_new() {
        gpui_platform::headless().run(|cx| {
            let path = config_file(&paired());
            let kept = config::load(&path).unwrap().unwrap().sidebar;
            let root = cx.new(|cx| root_for_test("m1", "s0", cx));
            root.update(cx, |root, cx| {
                root.restore_sidebar(kept, cx);
                assert!(!root.sidebar.collapsed);
                assert_eq!(root.sidebar.width, WIDTH);
                assert!(root.sidebar_view.read(cx).repos.is_empty() && root.sidebar_view.read(cx).folded.is_empty());
                assert!(root.sidebar_view.read(cx).order.is_empty());
                assert_eq!(root.sidebar_view.read(cx).grouping, Grouping::Repo);
                assert!(root.sidebar_view.read(cx).folded_groups.is_empty());
                assert!(root.last_opened.is_empty());
                assert_eq!(root.selected, None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn its_own_width_is_not_written() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar, cx);
                root.toggle_nesting(cx);
                assert_eq!(written(&path)["unnested"], true);
                assert!(written(&path)["width"].is_null());
                assert_eq!(saved(&path).width, None);

                // A width brought within bounds when the app opened is written as it is now.
                let mut json = paired();
                json["sidebar"] = serde_json::json!({"width": 1000});
                let path = config_file(&json);
                root.path = Ok(path.clone());
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar, cx);
                root.toggle_nesting(cx);
                assert_eq!(saved(&path).width, Some(MAX_WIDTH as u16));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_file_is_left_alone_while_the_sidebar_stays_as_kept() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.toggle_nesting(cx);
                assert!(saved(&path).unnested);
                // Gone: nothing reads it again until the sidebar changes.
                std::fs::remove_file(&path).unwrap();
                root.keep_sidebar(cx);
                assert_eq!(root.notice, None);
                root.toggle_nesting(cx);
                assert!(root.notice.is_some(), "the file was read again");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn folding_the_sidebar_is_not_written_so_the_app_opens_it_unfolded() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.toggle_sidebar(cx);
                assert!(root.sidebar.collapsed);
                assert!(written(&path).is_null(), "a sidebar as new leaves no trace");
                // Written with something else, as gasho-web's `useState(false)`.
                root.toggle_nesting(cx);
                assert!(written(&path).get("collapsed").is_none());
                root.restore_sidebar(saved(&path), cx);
                assert!(!root.sidebar.collapsed);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The repository /r1 on m1 (box) with its worktree /r1-wt started from it, and /r2 (Tools); /r1 on m2 (alpha) too.
    fn repo_machines() -> Vec<MachineInfo> {
        let session = |id: &str, path: &str, repo: &str, last: f64| {
            serde_json::json!({
                "sessionId": id, "managed": true, "cwd": path, "status": "idle", "lastActivityAt": last,
                "worktree": {"path": path, "repo": repo, "branch": id},
                "github": {"owner": "o", "name": if repo == "/r1" { "gasho" } else { "Tools" }},
            })
        };
        let mut child = session("s2", "/r1-wt", "/r1", 250.);
        child["launchedBy"] = serde_json::json!({"sessionId": "s1", "cwd": "/r1"});
        serde_json::from_value(serde_json::json!([
            {"id": "m1", "name": "box", "connected": true, "sessions": [
                session("s1", "/r1", "/r1", 300.), child, session("s3", "/r2", "/r2", 200.)
            ]},
            {"id": "m2", "name": "alpha", "connected": true, "sessions": [session("t1", "/r1", "/r1", 100.)]}
        ]))
        .unwrap()
    }

    fn shown(root: &Root, cx: &App) -> Vec<(String, String)> {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        root.lists(live, cx)
            .entries
            .iter()
            .map(|e| (e.machine_id.clone(), e.path.clone()))
            .collect()
    }

    // gasho-web's `repoChoices`, `narrowed` and its title: a repository is told apart by its working server and its
    // folder, and the list is narrowed to those picked that a worktree is in now.
    #[test]
    fn narrowing_to_a_repository_of_one_working_server_is_written_and_shows_them_all_once_it_is_gone() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list = repo_machines().into();
                }
                let (r1, r2) = (worktree::key("m1", "/r1"), worktree::key("m1", "/r2"));
                let pair = |m: &str, p: &str| (m.to_owned(), p.to_owned());
                root.pick_repo(Some(&r2), cx);
                root.pick_repo(Some(&r1), cx);
                assert_eq!(saved(&path).repos, [r1.clone(), r2.clone()]);
                assert_eq!(
                    shown(root, cx),
                    [pair("m1", "/r1"), pair("m1", "/r1-wt"), pair("m1", "/r2")]
                );
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let lists = root.lists(live, cx);
                assert_eq!(root.shown_list(live, &lists, cx).title(), "worktree · gasho、Tools");
                root.pick_repo(Some(&r1), cx);
                assert_eq!(saved(&path).repos, [r2.as_str()]);

                // Picked before, a repository no worktree is in, or one of a file written by name, narrows nothing, and
                // goes once another is checked.
                root.sidebar_view.as_mut(cx).repos = ["gone".to_owned(), "gasho".to_owned()].into();
                assert_eq!(shown(root, cx).len(), 4);
                root.pick_repo(Some(&r1), cx);
                assert_eq!(saved(&path).repos, [r1.as_str()]);
                root.pick_repo(None, cx);
                assert!(saved(&path).repos.is_empty());

                // Its worktree removed, the list narrowed to /r2 shows them all.
                root.pick_repo(Some(&r2), cx);
                assert_eq!(shown(root, cx), [pair("m1", "/r2")]);
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].sessions.retain(|s| s.session_id != "s3");
                }
                root.forget_worktree(&r2, cx);
                assert_eq!(shown(root, cx).len(), 3);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `worktreeNesting`: on unless turned off.
    #[test]
    fn the_worktrees_are_nested_unless_turned_off_which_is_written() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list = repo_machines().into();
                }
                root.pick_grouping(Grouping::Flat, cx);
                let nested = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let lists = root.lists(live, cx);
                    lists.rows.iter().filter(|r| r.under.is_some()).count()
                };
                assert_eq!(nested(root, cx), 1, "/r1-wt under /r1");
                root.toggle_nesting(cx);
                assert_eq!(nested(root, cx), 0);
                assert_eq!(written(&path)["unnested"], true);
                root.toggle_nesting(cx);
                assert_eq!(nested(root, cx), 1);
                assert_eq!(written(&path).get("unnested"), None);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `RepoFilter`: at the right of its button beside the page, below it in the drawer; the repositories,
    // then 分け方, 表示 and registering; a press outside it or on its button closes it.
    #[test]
    fn the_filter_opens_beside_its_button_in_the_order_of_gasho_web_and_closes_when_pressed_outside_or_on_it() {
        use gpui::{Modifiers, MouseButton, VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = repo_machines().into();
            }
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        let at = |cx: &mut VisualTestContext, selector: &'static str| cx.debug_bounds(selector);
        let open = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.sidebar_view.read(cx).filter_open);
        let press = |cx: &mut VisualTestContext, point| {
            cx.simulate_mouse_down(point, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(point, MouseButton::Left, Modifiers::none());
        };
        let button = at(cx, "repo-filter").expect("the filter's button");
        assert!(at(cx, "repo-filter-menu").is_none());
        press(cx, button.center());
        assert!(open(cx));
        let menu = at(cx, "repo-filter-menu").expect("the menu opens");
        assert_eq!(menu.left(), button.right() + px(4.));
        assert_eq!(menu.top(), button.top());

        let tops: Vec<_> = [
            "repo-all",
            "repo-filter-repos",
            "group-flat",
            "group-repo",
            "group-status",
            "nest",
            // Gasho Canary registers them in a panel of its own.
            #[cfg(not(feature = "canary"))]
            "repo-manage",
        ]
        .into_iter()
        .map(|s| at(cx, s).unwrap_or_else(|| panic!("{s} is drawn")).top())
        .collect();
        assert!(tops.is_sorted(), "{tops:?}");
        assert!(at(cx, "group-manual").is_none(), "gasho-hub keeps no headings");
        let mark = format!("repo-machine-{}", worktree::key("m2", "/r1")).leak();
        assert!(
            at(cx, mark).is_some(),
            "several working servers: each repository tells its own"
        );
        let alpha = format!("repo-{}", worktree::key("m2", "/r1")).leak();
        let box_ = format!("repo-{}", worktree::key("m1", "/r1")).leak();
        assert!(
            at(cx, alpha).unwrap().top() < at(cx, box_).unwrap().top(),
            "by name, then by working server"
        );

        // Checking leaves it open; a grouping picked closes it.
        let nest = at(cx, "nest").unwrap().center();
        press(cx, nest);
        assert!(open(cx) && root.read_with(cx, |root, cx| root.sidebar_view.read(cx).unnested));
        let by_repo = at(cx, "group-repo").unwrap().center();
        press(cx, by_repo);
        assert!(!open(cx));
        assert_eq!(
            root.read_with(cx, |root, cx| root.sidebar_view.read(cx).grouping),
            Grouping::Repo
        );

        // Its button again, or a press outside, closes it. (gpui keeps the bounds of what is no longer drawn: the state
        // tells.)
        press(cx, button.center());
        assert!(open(cx));
        press(cx, button.center());
        assert!(!open(cx));
        press(cx, button.center());
        press(cx, point(px(900.), px(450.)));
        assert!(!open(cx));

        // In the drawer: below its button, at its right edge.
        cx.simulate_resize(size(px(700.), px(900.)));
        root.update(cx, |root, cx| root.open_drawer(cx));
        // Once it has slid in.
        cx.executor().advance_clock(std::time::Duration::from_millis(800));
        root.update(cx, |_, cx| cx.notify());
        let button = at(cx, "repo-filter").expect("the drawer's filter");
        assert!(button.left() > px(0.), "{button:?}");
        press(cx, button.center());
        assert!(open(cx));
        let menu = at(cx, "repo-filter-menu").expect("the menu opens");
        assert_eq!(menu.top(), button.bottom() + px(4.));
        assert_eq!(menu.right(), button.right());
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's row of a worktree (`worktreeRow`'s `badge`): 「削除中」 while it is removed in the background (the trial
    // feature worktree-remove-background), before 「オフライン」 and 「確認」.
    #[test]
    fn a_row_says_it_is_being_removed_before_it_is_offline_or_waits() {
        let entry = |connected: bool| {
            let machine: MachineInfo = serde_json::from_value(serde_json::json!({
                "id": "m1", "name": "box", "connected": connected,
                "sessions": [{"sessionId": "s1", "cwd": "/wt", "managed": true, "status": "waiting",
                              "worktree": {"path": "/wt", "repo": "/repo", "branch": "wt"}}]
            }))
            .unwrap();
            worktree::worktrees(&[machine]).remove(0)
        };
        let (online, offline) = (entry(true), entry(false));
        assert_eq!(row_badge(&online, false, false, false), Some("確認".into()));
        assert_eq!(row_badge(&offline, false, false, false), Some("オフライン".into()));
        assert_eq!(row_badge(&online, false, false, true), Some("削除中".into()));
        assert_eq!(row_badge(&offline, false, false, true), Some("削除中".into()));
        let idle = WorktreeEntry {
            sessions: vec![],
            ..online
        };
        assert_eq!(row_badge(&idle, false, false, false), None);
        assert_eq!(
            row_badge(&idle, true, false, false),
            Some("確認".into()),
            "one folded under it waits"
        );
    }

    // gasho-web's 端末 badge (`updateToTell`, `hubUpdateToTell`) and プラグイン's (`updateCount` + `notInCatalog`).
    #[test]
    fn devices_tell_an_update_and_plugins_count_those_the_catalog_no_longer_lists() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                assert_eq!(devices_badge(live), None);
                live.machines.latest =
                    serde_json::from_value(serde_json::json!({"daemon": "1.2.0", "hub": "1.5.0"})).unwrap();
                live.machines.list = vec![
                    serde_json::from_value(serde_json::json!({"id": "m1", "name": "box", "connected": true,
                        "daemonVersion": "1.1.0", "update": {"canUpdate": true}}))
                    .unwrap(),
                ]
                .into();
                assert_eq!(devices_badge(live).as_deref(), Some("更新"), "an older gasho-daemon");
                // Gone back by itself from that very version: its row tells why, the badge does not.
                live.machines.list[0].update = serde_json::from_value(serde_json::json!({"canUpdate": true,
                    "rolledBack": {"from": "1.2.0", "to": "1.1.0", "at": 1.0}}))
                .unwrap();
                assert_eq!(devices_badge(live), None);
                live.machines.server = serde_json::from_value(serde_json::json!({"version": "1.4.0",
                    "update": {"canUpdate": true}}))
                .unwrap();
                assert_eq!(devices_badge(live).as_deref(), Some("更新"), "an older Gasho server");

                live.machines.plugins = serde_json::from_value(serde_json::json!([
                    {"id": "a", "manifest": {"version": "1.0.0"}},
                    {"id": "gone", "manifest": {"version": "1.0.0"}},
                    {"id": "mine", "dev": true, "manifest": {"version": "1.0.0"}}]))
                .unwrap();
                live.machines.catalog = serde_json::from_value(serde_json::json!({"repo": "r", "checkedAt": 1,
                    "plugins": [{"id": "a", "version": "1.1.0", "api": "1.0"}]}))
                .unwrap();
                assert_eq!(plugins_badge(live).as_deref(), Some("2"), "a's update, and gone");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's top bar on a phone: its parts 8 apart (`gap-2`), 「再接続中…」 pushed to its right (`ml-auto`) and the
    // header's toggle after it (`-mr-1`).
    #[test]
    fn the_top_bar_keeps_its_gaps_with_reconnecting_at_its_right() {
        use gpui::size;

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            if let Screen::Connected(live) = &mut root.screen {
                live.link = super::super::Link::Stopped;
            }
            root
        });
        cx.simulate_resize(size(px(700.), px(600.)));
        let bar = cx.debug_bounds("top-bar").expect("narrow, the top bar");
        let open = cx.debug_bounds("sidebar-open").unwrap();
        let name = cx.debug_bounds("top-bar-name").expect("sb, started from Gasho");
        let reconnecting = cx.debug_bounds("top-bar-reconnecting").expect("offline");
        let toggle = cx.debug_bounds("top-bar-header").unwrap();
        assert_eq!(open.left(), bar.left() + px(12.));
        assert_eq!(name.left(), open.right() + px(8.));
        assert_eq!(reconnecting.right(), toggle.left() - px(8.));
        assert_eq!(toggle.right(), bar.right() - px(12. - 4.));
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A window of [`repo_machines`], the worktrees grouped as `grouping`, s1 waiting for an answer, /r2 named, and
    /// m1 able to start sessions.
    fn heading_window(
        app: &mut gpui::TestAppContext,
        grouping: Grouping,
    ) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = super::super::parts::window_for_test(app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            root.sidebar_view.as_mut(cx).grouping = grouping;
            if let Screen::Connected(live) = &mut root.screen {
                let mut machines = repo_machines();
                machines[0].can_launch = true;
                machines[0].sessions[0].status = SessionStatus::Waiting;
                machines[0].worktree_names.insert("/r2".into(), "tools-name".into());
                live.machines.list = machines.into();
                live.route = Route::Home;
            }
            root
        });
        cx.simulate_resize(gpui::size(px(1400.), px(900.)));
        (root, cx)
    }

    // gasho-web's sidebar: the logo's glyph in a `size-5` box (`text-lg leading-none`); the list's title
    // `space-y-1` below the pages, with a notice `space-y-0.5` under it; a row with a description `min-h-9 py-1`, folded
    // too, where the description fades out in place; the アカウント dot at its slot's corner (`-top-0.5 -right-0.5`).
    #[test]
    fn the_sidebar_s_parts_lie_as_on_gasho_web() {
        use gpui::{Task, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Status);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let mut machines = live.machines.list.to_vec();
            machines[1].agents =
                serde_json::from_value(serde_json::json!({"claude": {"status": "loginRequired"}})).unwrap();
            live.machines.list = machines.into();
            root.sidebar_view.as_mut(cx).move_error = Some(("移せませんでした".into(), Task::ready(())));
        });
        let row = format!("worktree-{}", worktree::key("m1", "/r2"));
        let pages = laid(&root, cx, "nav-settings".into());
        let logo = cx.debug_bounds("sidebar-logo").expect("drawn");
        assert_eq!((logo.left(), logo.size), (px(18.), size(px(20.), px(20.))));
        let glyph = cx.debug_bounds("sidebar-logo-glyph").unwrap();
        assert_eq!(glyph.size.height, px(18.), "`text-lg leading-none`");
        let title = cx.debug_bounds("list-title").expect("unfolded");
        assert_eq!(title.top(), pages.bottom() + px(4.));
        let notice = cx.debug_bounds("move-error").expect("told");
        assert_eq!(notice.top(), title.bottom() + px(2.));
        assert_eq!(
            laid(&root, cx, row.clone()).size.height,
            px(44.),
            "「r2 · box」 under it"
        );
        let (dot, slot) = (
            cx.debug_bounds("accounts-dot").expect("alpha's Claude needs a login"),
            cx.debug_bounds("sidebar-accounts").unwrap(),
        );
        assert_eq!(dot.size, size(px(8. + 2. * 2.), px(8. + 2. * 2.)), "in its ring");
        assert_eq!(dot.top(), slot.top() + px((36. - 20.) / 2. - 2. - 2.));
        assert_eq!(dot.right(), slot.left() + px(10. + 20. + 2. + 2.));

        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.executor().advance_clock(Duration::from_millis(800));
        // The marks read come from the frame before the one drawn.
        laid(&root, cx, row.clone());
        let folded = laid(&root, cx, row);
        assert_eq!(folded.size, size(px(56. - 2. * 8.), px(44.)), "folded");
    }

    // gasho-web's `title`s of the buttons beside the worktrees' title: the filter's tells what the list is narrowed to
    // and how it is grouped.
    #[test]
    fn the_buttons_beside_the_list_s_title_say_what_they_do_under_the_pointer() {
        use super::super::tooltip::said_over;

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let says = |cx: &mut gpui::VisualTestContext, button: &'static str| {
            laid(&root, cx, button.into());
            said_over(cx, button).map(|(text, _)| text)
        };
        assert_eq!(says(cx, "repo-filter").as_deref(), Some("絞り込みと分け方"));
        // Gasho Canary has 「リポジトリを追加」 there.
        #[cfg(not(feature = "canary"))]
        assert_eq!(says(cx, "repo-clone").as_deref(), Some("リポジトリを clone"));

        root.update(cx, |root, cx| {
            root.pick_repo(Some(&worktree::key("m1", "/r2")), cx);
            root.pick_repo(Some(&worktree::key("m1", "/r1")), cx);
        });
        assert_eq!(
            says(cx, "repo-filter").as_deref(),
            Some("絞り込みと分け方（絞り込み：gasho、Tools）")
        );
        root.update(cx, |root, cx| {
            root.pick_grouping(Grouping::Repo, cx);
            root.sidebar_view
                .as_mut(cx)
                .group_order
                .insert(Grouping::Repo, vec![worktree::key("m1", "/r2")]);
        });
        assert_eq!(
            says(cx, "repo-filter").as_deref(),
            Some("絞り込みと分け方（絞り込み：gasho、Tools、分け方：リポジトリごと）")
        );
        assert_eq!(says(cx, "order-reset").as_deref(), Some("最後に使った順に戻す"));

        root.update(cx, |root, cx| root.toggle_filter(cx));
        assert_eq!(says(cx, "repo-filter"), None, "its menu is open");
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's drawer (motion's `drag="x"`): pulled to the left by more than 80px and let go, it closes. A press on
    // what is sorted is that one's alone (`stopPropagation`).
    #[test]
    fn the_drawer_pulled_to_the_left_closes_but_not_by_what_is_sorted() {
        use gpui::{Modifiers, MouseButton, VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Repo);
        cx.simulate_resize(size(px(740.), px(900.)));
        let redraw = |cx: &mut VisualTestContext| {
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
        };
        let open = |cx: &mut VisualTestContext| {
            redraw(cx);
            root.update(cx, |root, cx| root.open_drawer(cx));
            redraw(cx);
            // Once it has slid in.
            cx.executor().advance_clock(Duration::from_millis(800));
            redraw(cx);
        };
        // Pulled by `by` px in 0.8 s, too slow for its speed to close it; whether it is open then.
        let pulled = |cx: &mut VisualTestContext, from: Point<Pixels>, by: f32| {
            let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
            cx.simulate_mouse_down(from, MouseButton::Left, none);
            for step in 1..=4 {
                cx.executor().advance_clock(Duration::from_millis(200));
                cx.simulate_mouse_move(from - point(px(by * step as f32 / 4.), px(0.)), held, none);
            }
            cx.simulate_mouse_up(from - point(px(by), px(0.)), MouseButton::Left, none);
            redraw(cx);
            root.read_with(cx, |root, _| root.sidebar.drawer)
        };

        open(cx);
        // Under the rows, where nothing is.
        let empty = point(px(150.), px(800.));
        assert!(pulled(cx, empty, 60.), "not far enough");
        cx.executor().advance_clock(Duration::from_millis(800));
        assert!(!pulled(cx, empty, 100.), "closed");

        // A row alone under its heading is not sorted: the row is one of the undivided list.
        for (grouping, sorted) in [
            (Grouping::Flat, format!("sortable-{}", worktree::key("m1", "/r2"))),
            (Grouping::Repo, format!("heading-{}", worktree::key("m1", "/r1"))),
        ] {
            root.update(cx, |root, cx| root.pick_grouping(grouping, cx));
            open(cx);
            let at = laid(&root, cx, sorted.clone()).center();
            assert!(pulled(cx, at, 100.), "{sorted}");
        }
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web follows a row held over the whole window (`pointermove` on `window`): it is dragged in the drawer too,
    // which with its backdrop keeps the mouse from what is under them, and is let go over the backdrop.
    #[test]
    fn a_row_is_dragged_in_the_drawer_and_let_go_over_its_backdrop() {
        use gpui::{Modifiers, MouseButton, VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let root = saving_root(&paired(), cx).0;
            root.sidebar_view.as_mut(cx).grouping = Grouping::Flat;
            root
        });
        cx.simulate_resize(size(px(740.), px(900.)));
        cx.run_until_parked();
        root.update(cx, |root, cx| root.open_drawer(cx));
        cx.run_until_parked();
        // Once it has slid in.
        cx.executor().advance_clock(Duration::from_millis(800));
        let row = |cx: &mut VisualTestContext, path: &str| laid(&root, cx, format!("sortable-m1\u{1f}{path}"));
        let route = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.route.clone(),
                _ => unreachable!(),
            })
        };
        let opened = route(cx);
        let (a, c) = (row(cx, "/a"), row(cx, "/c"));
        assert!(a.top() < c.top());

        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(c.center(), MouseButton::Left, none);
        let over = a.center() - point(px(0.), px(10.));
        for _ in 0..2 {
            cx.simulate_mouse_move(over, held, none);
        }
        assert!(root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        // Right of the drawer.
        let backdrop = point(px(700.), over.y);
        cx.simulate_mouse_move(backdrop, held, none);
        cx.simulate_mouse_up(backdrop, MouseButton::Left, none);
        root.read_with(cx, |root, cx| {
            assert!(!root.sidebar_view.read(cx).sort.dragging());
            assert_eq!(order(root, cx), ["/c", "/a", "/b"]);
            assert!(root.sidebar.drawer, "still open");
        });
        assert_eq!(route(cx), opened);
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's sidebar on a phone: the drawer has no foot, and アカウント is the last of its pages, under 設定, with
    // 「要ログイン」 while a login is needed; it opens the accounts' screen and closes the drawer. A wide window keeps
    // the button at the sidebar's foot, and its pages have no アカウント.
    #[test]
    fn a_narrow_window_s_drawer_ends_its_pages_with_the_accounts_which_open_their_screen() {
        use gpui::{Modifiers, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let redraw = |cx: &mut gpui::VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let mut machines = live.machines.list.to_vec();
            machines[1].agents =
                serde_json::from_value(serde_json::json!({"claude": {"status": "loginRequired"}})).unwrap();
            live.machines.list = machines.into();
        });
        redraw(cx);
        redraw(cx);
        assert!(cx.debug_bounds("sidebar-accounts").is_some(), "at the foot");
        assert!(cx.debug_bounds("nav-accounts").is_none(), "not among the pages");

        cx.simulate_resize(size(px(700.), px(900.)));
        root.update(cx, |root, cx| root.open_drawer(cx));
        // Once it has slid in.
        cx.executor().advance_clock(Duration::from_millis(800));
        redraw(cx);
        redraw(cx);
        assert!(cx.debug_bounds("sidebar-accounts").is_none(), "no foot");
        let settings = laid(&root, cx, "nav-settings".into());
        let accounts = laid(&root, cx, "nav-accounts".into());
        assert_eq!(accounts.top(), settings.bottom() + px(2.));
        assert!(cx.debug_bounds("nav-accounts-login").is_some(), "要ログイン");

        cx.simulate_click(accounts.center(), Modifiers::none());
        redraw(cx);
        root.read_with(cx, |root, _| {
            assert!(!root.sidebar.drawer);
            assert_eq!(route(root), Route::Accounts);
        });
        let page = cx.debug_bounds("accounts-page").expect("the accounts' screen");
        assert!(page.size.width <= px(672.), "`max-w-2xl`: {page:?}");

        // Widened, the screen stays, and the button at the foot does not open the list beside it as well.
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(cx);
        assert!(cx.debug_bounds("sidebar-accounts").is_some());
        root.update(cx, |root, cx| root.toggle_accounts(cx));
        root.read_with(cx, |root, cx| {
            assert!(!root.accounts_page(cx).open);
            assert_eq!(route(root), Route::Accounts);
        });
    }

    /// Where the row `id` was laid out in the last frame.
    fn laid(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, id: String) -> Bounds<Pixels> {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(id.clone().leak())
            .unwrap_or_else(|| panic!("{id} is laid out"))
    }

    /// What the アカウント button's tip, which Gasho draws, tells now.
    fn tip(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, cx| {
            root.sidebar_view
                .read(cx)
                .tip
                .shown
                .as_ref()
                .map(|(label, _)| label.to_string())
        })
    }

    /// What egpui's tooltip, which the rows' tips go to, has said since this was last asked, after a frame.
    fn said(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        TIP_SAID.with(|said| std::mem::take(&mut *said.borrow_mut()))
    }

    #[test]
    fn two_line_rows_keep_their_height_and_nested_click_targets() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let row = |path| format!("worktree-{}", worktree::key("m1", path));
        let first = laid(&root, cx, row("/r1"));
        let child = laid(&root, cx, row("/r1-wt"));
        let next = laid(&root, cx, row("/r2"));
        assert_eq!(first.size.height, px(44.));
        assert_eq!(child.top(), first.bottom() + px(2.));
        assert_eq!(child.left(), first.left() + px(24.));
        assert_eq!(child.right(), first.right());
        assert_eq!(next.top(), child.bottom() + px(2.));
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's items nested under an item: each step in a box `ml-[19px] mt-0.5 border-l pl-1 space-y-0.5` under it,
    // so a row is 24px further in at each step, and the line of each box runs from under its item past every row in
    // it, those nested deeper too; the mark that folds them is `h-6 w-4`, `-left-1` of the row, in its middle.
    #[test]
    fn rows_nested_deeper_step_in_by_the_boxes_whose_lines_run_past_them_with_the_fold_mark_in_their_middle() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        root.update(cx, |root, cx| {
            let started = |id: &str, path: &str, from: &str, last: f64| {
                serde_json::from_value(serde_json::json!({
                    "sessionId": id, "managed": true, "cwd": path, "status": "idle", "lastActivityAt": last,
                    "worktree": {"path": path, "repo": "/r1", "branch": id},
                    "launchedBy": {"sessionId": "s1", "cwd": from},
                }))
                .unwrap()
            };
            if let Screen::Connected(live) = &mut root.screen {
                let mut machines = live.machines.list.to_vec();
                machines[0].sessions.push(started("s4", "/r1-wt2", "/r1-wt", 240.));
                machines[0].sessions.push(started("s5", "/r1-wt3", "/r1", 230.));
                live.machines.list = machines.into();
            }
            cx.notify();
        });
        let key = |path| worktree::key("m1", path);
        let row = |path| format!("worktree-{}", key(path));
        laid(&root, cx, row("/r1"));
        let (top, first) = (laid(&root, cx, row("/r1")), laid(&root, cx, row("/r1-wt")));
        let (second, back) = (laid(&root, cx, row("/r1-wt2")), laid(&root, cx, row("/r1-wt3")));
        assert_eq!(first.left(), top.left() + px(24.));
        assert_eq!(second.left(), top.left() + px(48.), "two steps in");
        assert_eq!(back.left(), first.left());
        assert_eq!(second.right(), top.right());

        let bounds = |name: String, cx: &mut gpui::VisualTestContext| {
            cx.debug_bounds(name.clone().leak())
                .unwrap_or_else(|| panic!("{name} is drawn"))
        };
        let outer = bounds(format!("nested-{}", key("/r1")), cx);
        assert_eq!(outer.left(), top.left() + px(19.));
        assert_eq!(outer.top(), top.bottom() + px(2.));
        assert_eq!(
            outer.bottom(),
            back.bottom(),
            "past the row nested deeper, to the last in it"
        );
        let inner = bounds(format!("nested-{}", key("/r1-wt")), cx);
        assert_eq!(inner.left(), first.left() + px(19.));
        assert_eq!(inner.top(), first.bottom() + px(2.));
        assert_eq!(inner.bottom(), second.bottom());

        for (path, row) in [("/r1", top), ("/r1-wt", first)] {
            let fold = bounds(format!("fold-{}", key(path)), cx);
            assert_eq!(fold.size, gpui::size(px(16.), px(24.)), "{path}");
            assert_eq!(fold.left(), row.left() - px(4.), "{path}");
            assert_eq!(fold.center().y, row.center().y, "{path}");
        }

        // Folded to icons: the boxes are only their gaps (`pt-0.5`), and every row lies at the same place across.
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.executor().advance_clock(Duration::from_secs(1));
        laid(&root, cx, row("/r1"));
        let (top, second) = (laid(&root, cx, row("/r1")), laid(&root, cx, row("/r1-wt2")));
        assert_eq!(second.left(), top.left());
        assert_eq!(second.size.width, top.size.width);
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's sidebar tooltip (`tip`): what Gasho gives the rows to tell, and where egpui's tooltip lies beside them.
    #[test]
    fn the_tip_tells_a_folded_row_s_name_or_an_open_named_worktree_s_branch() {
        use gpui::{Modifiers, VisualTestContext};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list[0]
                    .worktree_names
                    .insert("/r1".into(), "r1-name".into());
            }
        });
        let over = |cx: &mut VisualTestContext, at: Point<Pixels>| cx.simulate_mouse_move(at, None, Modifiers::none());
        let row = |machine: &str, path: &str| format!("worktree-{}", worktree::key(machine, path));
        let named = laid(&root, cx, row("m1", "/r2"));
        let unnamed = laid(&root, cx, row("m2", "/r1"));
        said(&root, cx);
        over(cx, unnamed.center());
        assert!(said(&root, cx).is_empty(), "open, a row tells nothing besides");
        over(cx, named.center());
        assert!(said(&root, cx).contains(&"ブランチ s3".to_owned()));
        cx.executor().advance_clock(Duration::from_millis(200));
        said(&root, cx);
        let face = cx.debug_bounds("tooltip").expect("it is drawn");
        assert!(
            face.left() >= named.right() + px(6.) && face.left() <= named.right() + px(10.),
            "{face:?}"
        );
        assert_eq!(face.center().y, named.center().y);

        // Folded, each row tells its name and its line.
        over(cx, point(px(900.), px(450.)));
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.executor().advance_clock(Duration::from_millis(800));
        let folded = laid(&root, cx, row("m1", "/r2"));
        said(&root, cx);
        over(cx, folded.center());
        assert!(said(&root, cx).contains(&"tools-name · Tools · box".to_owned()));
    }

    // 4rtofl/Gasho.Epic#1239 (8-13): gasho-web's `hover:bg-neutral-900`, which a theme's `--color-neutral-900` colors.
    #[test]
    fn a_row_under_the_pointer_is_on_the_theme_s_neutral_900() {
        use gpui::Modifiers;

        super::super::theme::set(&[("neutral-900".to_owned(), "#202122".to_owned())].into());
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        for row in [
            format!("worktree-{}", worktree::key("m1", "/r2")),
            "sidebar-accounts".to_owned(),
        ] {
            let at = laid(&root, cx, row.clone());
            cx.simulate_mouse_move(at.center(), None, Modifiers::none());
            laid(&root, cx, row.clone());
            cx.executor().advance_clock(Duration::from_secs(1));
            laid(&root, cx, row.clone());
            let boxes = super::super::parts::painted_boxes(cx);
            assert!(
                (boxes.iter()).any(|b| b.ground == 0x202122ff && b.bounds.contains(&at.center())),
                "{row} at {at:?}: {boxes:?}"
            );
        }
    }

    // As gasho-web's `:hover`, a key leaves the list holding its order while the pointer is over it; and folded, the
    // アカウント button tells its name until the pointer leaves it.
    #[test]
    fn the_list_s_hold_and_the_accounts_tip_stay_as_keys_are_pressed() {
        use gpui::Modifiers;

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let row = format!("worktree-{}", worktree::key("m1", "/r2"));
        let at = laid(&root, cx, row.clone());
        cx.simulate_mouse_move(at.center(), None, Modifiers::none());
        let held = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| {
            laid(root, cx, row.clone());
            root.read_with(cx, |root, cx| root.sidebar_view.read(cx).over_list)
        };
        assert!(held(&root, cx), "under the pointer");
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert!(held(&root, cx), "a key leaves it");

        // Folded, the アカウント button tells its name; a key leaves it.
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.simulate_mouse_move(point(px(900.), px(450.)), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_secs(1));
        laid(&root, cx, row.clone());
        let accounts = root
            .read_with(cx, |root, cx| root.sidebar_view.read(cx).tip.accounts.get())
            .expect("laid out");
        cx.simulate_mouse_move(accounts.center(), None, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(tip(&root, cx).as_deref(), Some("アカウント"));
        cx.simulate_keystrokes("a");
        cx.run_until_parked();
        assert_eq!(tip(&root, cx).as_deref(), Some("アカウント"), "a key leaves it");
    }

    // gasho-web's heading of a category (`renderGroup`, open).
    #[test]
    fn a_heading_tells_its_description_on_its_line_its_hint_and_its_count_while_folded() {
        use gpui::Modifiers;

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Repo);
        let group = "m1\u{1f}/r1".to_owned();
        let at =
            |cx: &mut gpui::VisualTestContext, part: &str| cx.debug_bounds(format!("heading-{part}{group}").leak());
        let heading = at(cx, "").expect("the heading");
        assert_eq!(heading.size.height, px(28.));
        let (title, description) = (at(cx, "title-").unwrap(), at(cx, "description-").unwrap());
        assert_eq!(title.top(), description.top(), "on one line");
        assert!(description.left() > title.right());
        assert!(at(cx, "badge-").is_none());
        let plus =
            |cx: &mut gpui::VisualTestContext, group: &str| cx.debug_bounds(format!("group-launch-{group}").leak());
        assert!(plus(cx, &group).is_some(), "m1 starts sessions");
        assert!(plus(cx, "m2\u{1f}/r1").is_none(), "m2 does not");

        cx.simulate_mouse_move(heading.center(), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("tooltip").is_some(),
            "its hint, once the pointer rests on it"
        );

        root.update(cx, |root, cx| root.toggle_fold_group(&group, cx));
        cx.run_until_parked();
        assert!(at(cx, "badge-").is_some(), "s1 waits for an answer");
    }

    // gasho-web's headings of the sidebar folded to its icons.
    #[test]
    fn folded_to_icons_a_folded_category_is_an_icon_that_opens_it_and_an_open_one_a_line() {
        use gpui::{Modifiers, MouseButton};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Repo);
        let group = "m1\u{1f}/r1".to_owned();
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.run_until_parked();
        let line = cx
            .debug_bounds(format!("heading-divider-{group}").leak())
            .expect("a line");
        let title = cx
            .debug_bounds("list-title-divider")
            .expect("the worktrees' title, a line");
        assert_eq!((title.left(), title.right()), (line.left(), line.right()));
        assert!(cx.debug_bounds(format!("heading-{group}").leak()).is_none());
        // Spaced as gasho-web's, whose margins fall together but at the top of the list.
        let mut lines: Vec<_> = ["m1\u{1f}/r1", "m1\u{1f}/r2", "m2\u{1f}/r1"]
            .map(|g| cx.debug_bounds(format!("heading-divider-{g}").leak()).expect("a line"))
            .into();
        lines.sort_by(|a, b| a.top().partial_cmp(&b.top()).unwrap());
        assert_eq!(lines[0].top() - title.bottom(), px(18.));
        let rows: Vec<_> = [("m1", "/r1"), ("m1", "/r1-wt"), ("m1", "/r2"), ("m2", "/r1")]
            .map(|(m, path)| laid(&root, cx, format!("worktree-{}", worktree::key(m, path))))
            .into();
        let below = |line: Bounds<Pixels>| {
            rows.iter()
                .filter(|r| r.top() > line.top())
                .map(|r| r.top())
                .fold(px(1e4), Pixels::min)
        };
        let above = |line: Bounds<Pixels>| {
            rows.iter()
                .filter(|r| r.top() < line.top())
                .map(|r| r.bottom())
                .fold(px(0.), Pixels::max)
        };
        assert_eq!(below(lines[1]) - lines[1].bottom(), px(8.), "to its first row");
        assert_eq!(lines[1].top() - above(lines[1]), px(8.), "from the row above");

        root.update(cx, |root, cx| root.toggle_fold_group(&group, cx));
        let icon = laid(&root, cx, format!("group-{group}"));
        said(&root, cx);
        cx.simulate_mouse_move(icon.center(), None, Modifiers::none());
        assert!(said(&root, cx).contains(&"gasho · box · 確認 1".to_owned()));
        cx.simulate_mouse_down(icon.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(icon.center(), MouseButton::Left, Modifiers::none());
        root.read_with(cx, |root, cx| {
            assert!(!root.sidebar.collapsed, "the sidebar opens");
            let folded = root.sidebar_view.read(cx).folded_groups.get(&Grouping::Repo);
            assert!(folded.is_none_or(|f| !f.contains(&group)), "with the category unfolded");
        });
    }

    // Radix's modal menus, which gasho-web's context menus are.
    #[test]
    fn while_a_menu_is_open_no_row_is_hovered_and_a_press_outside_only_closes_it() {
        use gpui::{Modifiers, MouseButton};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        let row = laid(&root, cx, format!("worktree-{}", worktree::key("m1", "/r2")));
        root.update(cx, |root, cx| {
            root.open_worktree_menu(&worktree::key("m1", "/r1"), point(px(300.), px(300.)), cx)
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("menu-backdrop").is_some());
        said(&root, cx);
        cx.simulate_mouse_move(row.center(), None, Modifiers::none());
        assert!(said(&root, cx).is_empty(), "the row is out of the pointer's reach");
        cx.simulate_mouse_down(row.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(row.center(), MouseButton::Left, Modifiers::none());
        root.read_with(cx, |root, _| {
            assert!(root.menu.is_none(), "the menu closes");
            assert!(
                matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home),
                "nothing opens"
            );
        });
    }

    // A browser moves the pointer where it is once the menu lies under it, and Radix's modal menu leaves the page out of
    // its reach: the heading's title (its hint) waiting to show does not.
    #[test]
    fn a_menu_opened_on_a_heading_leaves_its_hint_unshown_though_the_pointer_stays() {
        use gpui::{Modifiers, MouseButton};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Repo);
        let heading = cx.debug_bounds("heading-m1\u{1f}/r1").expect("the heading");
        cx.simulate_mouse_move(heading.center(), None, Modifiers::none());
        cx.simulate_mouse_down(heading.center(), MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(heading.center(), MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
        assert!(root.read_with(cx, |root, _| root.menu.is_some()), "its menu opens");
        // The frame after the menu's is drawn: a test window runs no callback of the next frame.
        cx.update(super::super::dialogs::move_in_place);
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(cx.debug_bounds("tooltip").is_none());
    }

    // gasho-web's `UnregisterDialog`, whose facts are a grid of `auto` labels and their values.
    #[test]
    fn taking_a_repository_off_lines_its_facts_up_after_the_longest_label() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Repo);
        root.update(cx, |root, cx| {
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list[0].repos =
                    serde_json::from_value(serde_json::json!([{"path": "/r1", "worktrees": []}])).unwrap();
            }
            root.open_repo_unregister("m1", "/r1", "gasho", cx);
        });
        cx.run_until_parked();
        let open = root.read_with(cx, |root, cx| {
            matches!(&root.screen, Screen::Connected(live)
                if matches!(live.dialog(cx), Some(super::super::dialogs::Dialog::RepoUnregister(_))))
        });
        assert!(open, "m1 has /r1 registered");
        let folder = cx.debug_bounds("fact-common-folder").expect("its folder");
        let server = cx
            .debug_bounds("fact-dialogs-working-server")
            .expect("its working server");
        assert_eq!(folder.left(), server.left());
        assert!(server.top() > folder.top());
    }

    // gasho-web's sidebar brings the item made active from elsewhere than the list into its view.
    #[test]
    fn the_worktree_opened_by_ctrl_alt_down_is_brought_into_the_list_s_view() {
        brought_into_view(500., "worktrees");
    }

    // The same, in a window low enough for the sidebar to scroll as one (gasho-web's `together`): the nav scrolls.
    #[test]
    fn the_worktree_opened_by_ctrl_alt_down_is_brought_into_the_view_of_the_sidebar_scrolled_as_one() {
        brought_into_view(360., "sidebar-list");
    }

    /// Opens each of 20 worktrees by Ctrl+Alt+↓ then back by Ctrl+Alt+↑ in a window `height` tall, whose sidebar
    /// scrolls in `view`.
    fn brought_into_view(height: f32, view: &'static str) {
        use gpui::{VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            root.sidebar_view.as_mut(cx).grouping = Grouping::Flat;
            let sessions: Vec<serde_json::Value> = (0..20)
                .map(|i| {
                    serde_json::json!({"sessionId": format!("s{i:02}"), "managed": true, "cwd": format!("/w{i:02}"), "status": "idle",
                        "lastActivityAt": 1000. - f64::from(i)})
                })
                .collect();
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![
                    serde_json::from_value(
                        serde_json::json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions}),
                    )
                    .unwrap(),
                ]
                .into();
                live.route = Route::Session {
                    machine: "m1".into(),
                    session_id: "s00".into(),
                };
            }
            root
        });
        cx.simulate_resize(size(px(1400.), px(height)));
        cx.run_until_parked();
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let row = |cx: &mut VisualTestContext, i: usize| {
            let selector = format!("sortable-{}", worktree::key("m1", &format!("/w{i:02}"))).leak();
            cx.debug_bounds(selector).expect("the row is drawn")
        };
        let view = cx.debug_bounds(view).expect("what scrolls");
        assert!(row(cx, 19).bottom() > view.bottom(), "the last is out of view at first");
        let last_id: &'static str = format!("worktree-{}", worktree::key("m1", "/w19")).leak();
        root.update(cx, |_, cx| cx.notify());
        assert!(cx.debug_bounds(last_id).is_none());
        for _ in 0..19 {
            cx.simulate_keystrokes("ctrl-alt-down");
        }
        // The frame it asked for, in which it scrolled.
        root.update(cx, |_, cx| cx.notify());
        let open = root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => live.route.clone(),
            _ => unreachable!(),
        });
        assert!(
            matches!(&open, Route::Session { session_id, .. } if session_id == "s19"),
            "{open:?}"
        );
        let last = row(cx, 19);
        assert!(
            last.top() >= view.top() && last.bottom() <= view.bottom(),
            "{last:?} in {view:?}"
        );
        assert_eq!(last.bottom(), view.bottom(), "scrolled as little as it takes");
        assert!(cx.debug_bounds(last_id).is_some());

        // Up again to the first: it comes back into view at the top.
        for _ in 0..19 {
            cx.simulate_keystrokes("ctrl-alt-up");
        }
        root.update(cx, |_, cx| cx.notify());
        assert_eq!(row(cx, 0).top(), view.top());
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `max-h-64 min-h-8` box of the repositories, in a menu no taller than the window allows.
    #[test]
    fn the_repositories_scroll_in_a_box_of_about_eight_rows_which_shrinks_first_on_a_low_window() {
        use gpui::{Modifiers, MouseButton, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            let sessions: Vec<serde_json::Value> = (0..12)
                .map(|i| {
                    let path = format!("/repo{i:02}");
                    serde_json::json!({"sessionId": format!("s{i}"), "managed": true, "cwd": path, "status": "idle",
                        "worktree": {"path": path, "repo": path, "branch": "main"}})
                })
                .collect();
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![
                    serde_json::from_value(
                        serde_json::json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions}),
                    )
                    .unwrap(),
                ]
                .into();
            }
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        let button = cx.debug_bounds("repo-filter").unwrap();
        cx.simulate_mouse_down(button.center(), MouseButton::Left, Modifiers::none());
        let repos = cx.debug_bounds("repo-filter-repos").unwrap();
        assert_eq!(repos.size.height, px(256.));
        // Each scroller has its scrollbar, and gives up its 6px while it overflows: the repositories' box, and not the
        // menu, which the window has room for. (Drawn once more, as it settles once it finds whether it overflows.)
        let settled = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
        };
        settled(cx);
        let first = format!("repo-{}", worktree::key("m1", "/repo00")).leak();
        let repos = cx.debug_bounds("repo-filter-repos").unwrap();
        assert_eq!(cx.debug_bounds(first).unwrap().size.width, repos.size.width - px(6.));
        // The menu's last item: Gasho Canary's has none that registers repositories (add-repo).
        let last = if cfg!(feature = "canary") {
            "nest"
        } else {
            "repo-manage"
        };
        // The menu's border and padding.
        let inside_menu = |cx: &mut gpui::VisualTestContext| {
            let menu = cx.debug_bounds("repo-filter-menu").unwrap();
            menu.size.width - px(2. + 12.) - cx.debug_bounds(last).unwrap().size.width
        };
        assert_eq!(inside_menu(cx), px(0.));

        cx.simulate_resize(size(px(1400.), px(400.)));
        let menu = cx.debug_bounds("repo-filter-menu").unwrap();
        let repos = cx.debug_bounds("repo-filter-repos").unwrap();
        assert!(menu.size.height <= px(400. - 16.), "{menu:?}");
        assert!(menu.top() >= px(8.) && menu.bottom() <= px(392.), "{menu:?}");
        assert!(
            repos.size.height < px(256.) && repos.size.height >= px(32.),
            "{repos:?}"
        );
        let last = cx.debug_bounds(last).unwrap();
        assert!(last.bottom() <= menu.bottom(), "the parts under it show whole");

        // Lower than its parts that do not shrink: the menu scrolls, and gives up its bar's room.
        cx.simulate_resize(size(px(1400.), px(240.)));
        settled(cx);
        let menu = cx.debug_bounds("repo-filter-menu").unwrap();
        assert_eq!(menu.size.height, px(240. - 16.));
        assert_eq!(inside_menu(cx), px(6.));
        // 4rtofl/Gasho.Epic#1907.
        let out = super::super::scrollbar::out_at_ends(cx, "repo-filter-menu", menu, crate::ui::theme::RADIUS_XL);
        assert!(out.iter().all(|out| *out < 0.01), "{out:?}px out of {menu:?}");
    }

    #[test]
    fn folding_a_worktree_is_written() {
        gpui_platform::headless().run(|cx| {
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The height of a window whose sidebar leaves its list just room enough to scroll alone. In Gasho Canary 端末 is in the
    /// settings: a row less.
    const LIST_ALONE: f32 = if cfg!(feature = "canary") {
        518. - ROW_HEIGHT
    } else {
        518.
    };

    // gasho-web's `scrolled`: once the list is scrolled more than 2px under the part of the sidebar that stays, that part
    // casts a 1px line of white at 7% and a shadow `0 8px 16px -12px` of black at 25% on it, over `transition-shadow`.
    #[test]
    fn the_part_that_stays_casts_a_line_and_a_shadow_on_the_list_scrolled_under_it() {
        use gpui::{VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| saving_root(&paired(), cx).0);
        // Low enough for the list to scroll, with room enough for it to scroll alone.
        cx.simulate_resize(size(px(1400.), px(LIST_ALONE)));
        cx.run_until_parked();
        let overflows = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).list_scroll.max_offset().y);
        assert!(overflows > px(3.), "{overflows:?}");
        let scrolled = |y: f32, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                root.sidebar_view.read(cx).list_scroll.set_offset(point(px(0.), px(-y)));
                cx.notify();
            });
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(150));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            cx.debug_bounds("sidebar-scrolled")
        };
        assert_eq!(scrolled(0., cx), None);
        assert_eq!(scrolled(2., cx), None, "2px down");
        let caster = scrolled(3., cx).expect("3px down");
        assert_eq!(caster.bottom(), cx.debug_bounds("worktrees").expect("drawn").top());
        assert_eq!(scrolled(0., cx), None, "back at the top");
    }

    // gasho-web's `together`: once the part of the sidebar that stays leaves the list less than `LIST_MIN` (144), the
    // two scroll as one, and the part that stays casts no shadow; with room enough, the list scrolls alone under it.
    #[test]
    fn a_low_window_scrolls_the_sidebar_as_one_and_a_taller_one_its_list_alone() {
        use gpui::{Bounds, Pixels, VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| saving_root(&paired(), cx).0);
        let drawn = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(150));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        let bounds = |name: &'static str, cx: &mut VisualTestContext| -> Bounds<Pixels> {
            cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
        };
        let scrolled = |height: f32, cx: &mut VisualTestContext| {
            cx.simulate_resize(size(px(1400.), px(height)));
            drawn(cx);
            root.update(cx, |root, cx| {
                let down = root.sidebar_view.read(cx).list_scroll.max_offset().y;
                assert!(down > px(3.), "{height}: {down:?}");
                root.sidebar_view.read(cx).list_scroll.set_offset(point(px(0.), -down));
                cx.notify();
            });
            drawn(cx);
            let moved = bounds("sidebar-list", cx).top() - bounds("sidebar-fixed", cx).top();
            (moved, cx.debug_bounds("sidebar-scrolled"))
        };
        let (moved, shadow) = scrolled(360., cx);
        assert!(
            moved > px(0.),
            "the part that stays scrolled up with the list: {moved:?}"
        );
        assert_eq!(shadow, None);
        let (moved, shadow) = scrolled(LIST_ALONE, cx);
        assert_eq!(moved, px(0.), "the part that stays stays");
        assert!(shadow.is_some());
    }

    #[test]
    fn its_width_is_written_once_dragged() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let drag = |x: f32| MouseMoveEvent {
                    position: point(px(x), px(10.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                };
                root.sidebar.fit(1600.);
                root.press_edge(Pane::Sidebar, WIDTH, 1, cx);
                root.drag_edges(&drag(300.4), cx);
                // Written when the button is let go, not while it is dragged.
                assert_eq!(saved(&path).width, None);
                root.release_edges(cx);
                assert_eq!(saved(&path).width, Some(300));

                // Dragged past its bounds, it stops at them.
                root.press_edge(Pane::Sidebar, 300., 1, cx);
                root.drag_edges(&drag(9999.), cx);
                root.release_edges(cx);
                assert_eq!(saved(&path).width, Some(MAX_WIDTH as u16));

                // Pressed twice, its edge takes it back to its own width, which is not written.
                root.press_edge(Pane::Sidebar, MAX_WIDTH, 2, cx);
                assert_eq!(root.sidebar.width, WIDTH);
                assert_eq!(saved(&path).width, None);

                // In a window of 800, it leaves the narrowest panel and a strip of the conversation: 280 at the widest.
                root.sidebar.fit(800.);
                root.press_edge(Pane::Sidebar, WIDTH, 1, cx);
                root.drag_edges(&drag(9999.), cx);
                root.release_edges(cx);
                assert_eq!(saved(&path).width, Some(280));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `clampSidebarWidth`.
    #[test]
    fn its_width_is_whole_within_200_and_360_and_leaves_the_window_520() {
        for (width, window, shown) in [
            (300.4, 1600., 300.),
            (400., 1600., MAX_WIDTH),
            (100., 1600., MIN_WIDTH),
            (300., 800., 280.),
            (300., 768., 248.),
            (300., 700., MIN_WIDTH),
        ] {
            assert_eq!(clamp_width(width, window), shown, "{width} in {window}");
        }
    }

    #[test]
    fn reordering_the_worktrees_is_written() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let path = root.path.clone().unwrap();
                let c = worktree::key("m1", "/c");
                let (a, b) = (worktree::key("m1", "/a"), worktree::key("m1", "/b"));
                root.reorder(SortList::Worktrees, moving_ids(&[&c, &a, &b]), cx);
                assert_eq!(order(root, cx), ["/c", "/a", "/b"]);
                let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);
                let first = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen")
                    };
                    root.sidebar_entries(live, &root.narrowed(live, cx), cx)[0].path.clone()
                };
                root.pick_grouping(Grouping::Repo, cx);
                assert_eq!(first(root, cx), "/a");
                root.pick_grouping(Grouping::Flat, cx);
                assert_eq!(first(root, cx), "/c");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_headings_show_only_with_a_gasho_hub_that_keeps_them() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.pick_grouping(Grouping::Manual, cx);
                // An older gasho-hub: the worktrees show ungrouped, in the order dragged into.
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen")
                };
                assert_eq!(root.shown_grouping(live, cx), Grouping::Flat);
                with_headings(root);
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &[]), (grouping::OTHER, &["/b", "/c"])])
                );
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_order_within_a_heading_is_kept_on_this_device() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                with_headings(root);
                root.pick_grouping(Grouping::Manual, cx);
                let (b, c) = (worktree::key("m1", "/b"), worktree::key("m1", "/c"));
                let a = worktree::key("m1", "/a");
                root.reorder(
                    SortList::Moving,
                    moving(&[("h1", &[&a]), ("h2", &[]), (grouping::OTHER, &[&c, &b])]),
                    cx,
                );
                assert_eq!(
                    root.sidebar_view.read(cx).move_error.as_ref().map(|(text, _)| text),
                    None
                );
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &[]), (grouping::OTHER, &["/c", "/b"])])
                );
                let kept = saved(&path);
                assert_eq!(kept.grouping, Grouping::Manual);
                assert_eq!(
                    kept.row_order[&Grouping::Manual][grouping::OTHER],
                    [c.clone(), b.clone()]
                );

                assert!(written(&path).get("headingOrder").is_none());

                // Opened again: the same order.
                root.restore_sidebar(kept.clone(), cx);
                with_headings(root);
                assert_eq!(shown_groups(root, cx)[2].1, ["/c", "/b"]);
                // From a file written before, which kept it apart.
                let older: config::Sidebar = serde_json::from_value(serde_json::json!({
                    "grouping": "manual",
                    "headingOrder": {(grouping::OTHER): [c, b]},
                }))
                .unwrap();
                root.restore_sidebar(older, cx);
                with_headings(root);
                assert_eq!(shown_groups(root, cx)[2].1, ["/c", "/b"]);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // A row dragged near the end of the sidebar scrolled as one scrolls the sidebar, the part that stays with it.
    #[test]
    fn a_row_dragged_near_the_end_of_the_sidebar_scrolled_as_one_scrolls_it() {
        use gpui::{Modifiers, MouseButton, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let root = saving_root(&paired(), cx).0;
            root.sidebar_view.as_mut(cx).grouping = Grouping::Flat;
            root
        });
        cx.simulate_resize(size(px(1400.), px(398.)));
        cx.run_until_parked();
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let list = cx.debug_bounds("sidebar-list").expect("the sidebar");
        let row = cx.debug_bounds("sortable-m1\u{1f}/a").expect("the row is drawn");
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(row.center(), MouseButton::Left, none);
        let end = point(row.center().x, list.bottom() - px(2.));
        cx.simulate_mouse_move(end, held, none);
        cx.simulate_mouse_move(end, held, none);
        assert!(root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        for _ in 0..10 {
            cx.executor().advance_clock(Duration::from_millis(16));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let down = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).list_scroll.offset().y);
        assert!(down < px(0.), "{down:?}");
        let fixed = cx.debug_bounds("sidebar-fixed").expect("the part that stays");
        assert_eq!(fixed.top(), list.top() + down);
        cx.simulate_keystrokes("escape");
        cx.simulate_mouse_up(end, MouseButton::Left, none);
    }

    #[test]
    fn a_row_dragged_by_the_mouse_follows_it_takes_the_place_it_is_let_go_in_and_is_not_opened() {
        use gpui::{Modifiers, MouseButton, VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| {
            let root = saving_root(&paired(), cx).0;
            root.sidebar_view.as_mut(cx).grouping = Grouping::Flat;
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        let row = |cx: &mut VisualTestContext, path: &str| {
            // gpui looks up only a `&'static str`.
            let selector = format!("sortable-m1\u{1f}{path}").leak();
            cx.debug_bounds(selector).expect("the row is drawn")
        };
        let route = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.route.clone(),
                _ => unreachable!(),
            })
        };
        let opened = route(cx);
        let (a, c) = (row(cx, "/a"), row(cx, "/c"));
        assert!(a.top() < row(cx, "/b").top() && row(cx, "/b").top() < c.top());
        let none = Modifiers::none();
        let held = Some(MouseButton::Left);
        cx.simulate_mouse_down(c.center(), MouseButton::Left, none);
        // Not yet 4 pixels away: not dragged.
        cx.simulate_mouse_move(c.center() - point(px(0.), px(3.)), held, none);
        assert!(!root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        // Over /a: it follows the pointer, no higher than the first row, and takes /a's place at once.
        let to = a.center() - point(px(0.), px(10.));
        cx.simulate_mouse_move(to, held, none);
        cx.simulate_mouse_move(to, held, none);
        assert!(root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        assert_eq!(row(cx, "/c").top(), a.top());
        assert_eq!(row(cx, "/c").left(), c.left());
        assert_eq!(root.read_with(cx, order), ["/a", "/b", "/c"]);
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        assert_eq!(root.read_with(cx, order), ["/c", "/a", "/b"]);
        let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
        assert_eq!(saved(&path).order, keys);
        // The button let go on it does not open it.
        assert_eq!(route(cx), opened);

        // Esc while dragged: back where it was, and nothing written.
        let (a, b) = (row(cx, "/a"), row(cx, "/b"));
        cx.simulate_mouse_down(b.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(a.center() + point(px(0.), px(10.)), held, none);
        cx.simulate_mouse_move(a.center(), held, none);
        assert!(root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        cx.simulate_keystrokes("escape");
        assert!(!root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        cx.simulate_mouse_up(a.center(), MouseButton::Left, none);
        assert_eq!(root.read_with(cx, order), ["/c", "/a", "/b"]);
        assert_eq!(saved(&path).order, keys);

        // The window going to the back: let go where it is, as gasho-web's `onBlur`. Once /b has slid back where it
        // was: until then it is drawn over the others, and may be over /c.
        let b = worktree::key("m1", "/b");
        for _ in 0..200 {
            if !root.read_with(cx, |root, cx| {
                root.sidebar_view.read(cx).sort.raised(&SortList::Worktrees, &b)
            }) {
                break;
            }
            cx.executor().advance_clock(Duration::from_millis(10));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let c = row(cx, "/c");
        // Over the middle of the row below (the rows below may be sliding still).
        let below = c.center() + point(px(0.), c.size.height + px(10.));
        cx.simulate_mouse_down(c.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(below, held, none);
        cx.simulate_mouse_move(below, held, none);
        root.update(cx, |root, cx| root.window_activation_changed(false, cx));
        assert!(!root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        let keys: Vec<String> = ["/a", "/c", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
        assert_eq!(saved(&path).order, keys);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A window `width` wide whose sidebar shows 「手で決めた状態」: /a under h1, none under h2, and /b (the one open) and /c
    /// under 「その他」. The `worktree.place` its gasho-hub is sent.
    fn manual_window(
        app: &mut gpui::TestAppContext,
        width: f32,
    ) -> (
        Entity<Root>,
        &mut gpui::VisualTestContext,
        impl Fn() -> Option<serde_json::Value> + use<>,
    ) {
        let (root, cx) = super::super::parts::window_for_test(app, |cx| {
            let mut root = saving_root(&paired(), cx).0;
            with_headings(&mut root);
            root.sidebar_view.as_mut(cx).grouping = Grouping::Manual;
            root
        });
        let sent = root.update(cx, |root, cx| heading::tests::connect(root, "worktree.place", cx));
        cx.simulate_resize(gpui::size(px(width), px(900.)));
        cx.run_until_parked();
        (root, cx, sent)
    }

    /// Once what slides in the sidebar, or the drawer, is where it goes.
    fn settle(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) {
        for _ in 0..2 {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(800));
            root.update(cx, |_, cx| cx.notify());
        }
    }

    /// The item `id` of the sidebar's list held at `grab` by the mouse, moved until its top is to show at `top`, and let
    /// go. Where its top showed before that.
    fn dragged(
        root: &Entity<Root>,
        cx: &mut gpui::VisualTestContext,
        id: &str,
        grab: Point<Pixels>,
        top: Pixels,
    ) -> Pixels {
        use gpui::{Modifiers, MouseButton};

        let item = format!("sortable-{id}");
        let to = grab + point(px(0.), top - laid(root, cx, item.clone()).top());
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(grab, MouseButton::Left, none);
        for _ in 0..2 {
            cx.simulate_mouse_move(to, held, none);
        }
        assert!(
            root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()),
            "{id}"
        );
        let shown = laid(root, cx, item).top();
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        cx.run_until_parked();
        shown
    }

    /// [`dragged`], the row of the worktree at `path` held at its middle.
    fn dragged_row(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, path: &str, top: Pixels) -> Pixels {
        let key = worktree::key("m1", path);
        let grab = laid(root, cx, format!("sortable-{key}")).center();
        dragged(root, cx, &key, grab, top)
    }

    /// The middle of the heading `id` with the room over it: a row dragged goes past the heading once its top is above
    /// that, or its bottom below.
    fn heading_middle(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, id: &str) -> Pixels {
        laid(root, cx, format!("heading-{id}")).center().y - px(heading::ABOVE / 2.)
    }

    fn near(a: Pixels, b: Pixels) -> bool {
        (a - b).abs() < px(1.)
    }

    // 4rtofl/Gasho.Epic#1542, as it was reported: a row was lifted, but neither followed the mouse nor went anywhere.
    #[test]
    fn a_row_dragged_under_its_heading_follows_the_mouse_and_takes_the_place_it_is_let_go_in() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx, _sent) = manual_window(&mut app, 1400.);
        let opened = root.read_with(cx, |root, _| route(root));
        let b = laid(&root, cx, format!("sortable-{}", worktree::key("m1", "/b")));
        let c = laid(&root, cx, format!("sortable-{}", worktree::key("m1", "/c")));
        assert!(b.top() < c.top());
        let top = b.top() - px(4.);
        let shown = dragged_row(&root, cx, "/c", top);
        assert!(near(shown, top), "under the pointer: {shown:?}, not {top:?}");
        root.read_with(cx, |root, cx| {
            assert_eq!(
                shown_groups(root, cx),
                groups_of(&[("h1", &["/a"]), ("h2", &[]), (grouping::OTHER, &["/c", "/b"])])
            );
            assert!(
                root.sidebar_view.read(cx).placing.is_empty(),
                "gasho-hub keeps no order within a heading"
            );
            assert_eq!(route(root), opened, "the button let go on it does not open it");
            let path = root.path.clone().unwrap();
            let keys = ["/c", "/b"].map(|p| worktree::key("m1", p));
            assert_eq!(saved(&path).row_order[&Grouping::Manual][grouping::OTHER], keys);
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        });
    }

    // 4rtofl/Gasho.Epic#1542, gasho-web's `MovableGroupItems`: the row is under the heading above the place it is let go
    // in, and never above the first heading.
    #[test]
    fn a_row_dragged_past_a_heading_goes_under_it_where_it_is_let_go_and_gasho_hub_is_told_once() {
        /// Where the row's top is taken.
        enum To {
            /// Just above the middle of this heading, coming from below it.
            Above(&'static str),
            /// Just far enough down for its bottom to be below the middle of this heading.
            Below(&'static str),
            /// Just above the middle of the row of this worktree.
            Before(&'static str),
            /// Over everything in the list.
            Top,
        }
        type Shown = [(&'static str, &'static [&'static str]); 3];
        let cases: [(&str, To, Option<&str>, Shown); 4] = [
            // Under h2, which has no row.
            (
                "/c",
                To::Above(grouping::OTHER),
                Some("h2"),
                [("h1", &["/a"]), ("h2", &["/c"]), (grouping::OTHER, &["/b"])],
            ),
            (
                "/c",
                To::Before("/a"),
                Some("h1"),
                [("h1", &["/c", "/a"]), ("h2", &[]), (grouping::OTHER, &["/b"])],
            ),
            (
                "/b",
                To::Top,
                Some("h1"),
                [("h1", &["/b", "/a"]), ("h2", &[]), (grouping::OTHER, &["/c"])],
            ),
            // Under none.
            (
                "/a",
                To::Below(grouping::OTHER),
                None,
                [("h1", &[]), ("h2", &[]), (grouping::OTHER, &["/a", "/b", "/c"])],
            ),
        ];
        for (path, to, heading, groups) in cases {
            let mut app = gpui::TestAppContext::single();
            let (root, cx, sent) = manual_window(&mut app, 1400.);
            let opened = root.read_with(cx, |root, _| route(root));
            let first = heading_middle(&root, cx, "h1") - px((28. + heading::ABOVE) / 2.);
            let row = |cx: &mut gpui::VisualTestContext, path: &str| {
                laid(&root, cx, format!("sortable-{}", worktree::key("m1", path)))
            };
            let top = match to {
                To::Above(id) => heading_middle(&root, cx, id) - px(2.),
                To::Below(id) => heading_middle(&root, cx, id) + px(2.) - row(cx, path).size.height,
                To::Before(path) => row(cx, path).center().y - px(2.),
                To::Top => first - px(40.),
            };
            let shown = dragged_row(&root, cx, path, top);
            // No higher than the first heading.
            let expected = top.max(first);
            assert!(near(shown, expected), "{path}: {shown:?}, not {expected:?}");
            let wire = sent().unwrap_or_else(|| panic!("{path} is put under {heading:?}"));
            assert_eq!(
                (
                    wire["machine"].as_str(),
                    wire["path"].as_str(),
                    wire["heading"].as_str()
                ),
                (Some("m1"), Some(path), heading)
            );
            root.read_with(cx, |root, cx| {
                assert_eq!(root.sidebar_view.read(cx).placing.len(), 1, "{path}: told once");
                assert_eq!(shown_groups(root, cx), groups_of(&groups), "{path}");
                assert_eq!(route(root), opened, "{path}");
                std::fs::remove_dir_all(root.path.as_ref().unwrap().parent().unwrap()).unwrap();
            });
        }
    }

    // 4rtofl/Gasho.Epic#1542: a folded heading takes a row as another does, and then shows it only if it is the one open.
    #[test]
    fn a_row_dragged_under_a_folded_heading_goes_there_and_shows_only_if_it_is_the_one_open() {
        let cases: [(&str, &[&str], &[&str]); 2] = [("/c", &[], &["/b"]), ("/b", &["/b"], &["/c"])];
        for (path, folded, rest) in cases {
            let mut app = gpui::TestAppContext::single();
            let (root, cx, sent) = manual_window(&mut app, 1400.);
            root.update(cx, |root, cx| root.toggle_fold_group("h1", cx));
            // The headings under it slide up.
            settle(&root, cx);
            // The open row among them, which [`shown_groups`] knows nothing of.
            let shown = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| -> Vec<(String, Vec<String>)> {
                root.read_with(cx, |root, cx| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let lists = root.lists(live, cx);
                    let paths = |g: &Group| -> Vec<String> {
                        g.rows.iter().map(|r| lists.entries[r.index].path.clone()).collect()
                    };
                    lists.groups.iter().map(|g| (g.id.clone(), paths(g))).collect()
                })
            };
            assert!(shown(&root, cx)[0].1.is_empty(), "/a is hidden");
            let top = heading_middle(&root, cx, "h2") - px(2.);
            let drawn = dragged_row(&root, cx, path, top);
            assert!(near(drawn, top), "{path}: {drawn:?}, not {top:?}");
            let wire = sent().unwrap_or_else(|| panic!("{path} is put under h1"));
            assert_eq!(
                (wire["path"].as_str(), wire["heading"].as_str()),
                (Some(path), Some("h1"))
            );
            assert_eq!(
                shown(&root, cx),
                groups_of(&[("h1", folded), ("h2", &[]), (grouping::OTHER, rest)])
            );
            root.update(cx, |root, cx| root.toggle_fold_group("h1", cx));
            let mut unfolded = shown(&root, cx).remove(0).1;
            unfolded.sort();
            assert_eq!(unfolded, ["/a", path]);
            let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
            std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    // 4rtofl/Gasho.Epic#1542, gasho-web's `movesOfDrop`.
    #[test]
    fn a_selected_row_dragged_under_another_heading_takes_the_others_selected_with_it() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx, sent) = manual_window(&mut app, 1400.);
        root.update(cx, |root, cx| {
            root.sidebar_view.as_mut(cx).selection = ["/b", "/c"].iter().map(|p| worktree::key("m1", p)).collect();
        });
        let top = heading_middle(&root, cx, grouping::OTHER) - px(2.);
        dragged_row(&root, cx, "/c", top);
        for path in ["/b", "/c"] {
            let wire = sent().unwrap_or_else(|| panic!("{path} is put under h2"));
            assert_eq!(
                (wire["path"].as_str(), wire["heading"].as_str()),
                (Some(path), Some("h2"))
            );
        }
        root.read_with(cx, |root, cx| {
            assert_eq!(
                shown_groups(root, cx),
                groups_of(&[("h1", &["/a"]), ("h2", &["/b", "/c"])])
            );
            std::fs::remove_dir_all(root.path.as_ref().unwrap().parent().unwrap()).unwrap();
        });
    }

    // 4rtofl/Gasho.Epic#1542: in the drawer of a narrow window, and in the sidebar folded to its icons, whose headings
    // are lines.
    #[test]
    fn a_row_goes_under_another_heading_in_the_drawer_and_among_the_icons_too() {
        for icons in [false, true] {
            let mut app = gpui::TestAppContext::single();
            let (root, cx, sent) = manual_window(&mut app, if icons { 1400. } else { 740. });
            root.update(cx, |root, cx| {
                if icons {
                    root.toggle_sidebar(cx);
                } else {
                    root.open_drawer(cx);
                }
            });
            settle(&root, cx);
            root.read_with(cx, |root, _| {
                assert_eq!((root.sidebar.collapsed, root.sidebar.drawer), (icons, !icons));
            });
            let middle = if icons {
                laid(&root, cx, format!("heading-divider-{}", grouping::OTHER))
                    .center()
                    .y
            } else {
                heading_middle(&root, cx, grouping::OTHER)
            };
            let top = middle - px(2.);
            let shown = dragged_row(&root, cx, "/c", top);
            assert!(near(shown, top), "icons: {icons}, {shown:?}, not {top:?}");
            let wire = sent().unwrap_or_else(|| panic!("/c is put under h2, icons: {icons}"));
            assert_eq!(
                (wire["path"].as_str(), wire["heading"].as_str()),
                (Some("/c"), Some("h2"))
            );
            root.read_with(cx, |root, cx| {
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/c"]), (grouping::OTHER, &["/b"])])
                );
                assert_eq!(root.sidebar.drawer, !icons, "still open");
                std::fs::remove_dir_all(root.path.as_ref().unwrap().parent().unwrap()).unwrap();
            });
        }
    }

    // A heading dragged takes its category along, in 「手で決めた状態」 too, whose headings are in the list of its rows as
    // well; and the rows of another grouping are dragged within their category.
    #[test]
    fn the_headings_and_the_rows_of_another_grouping_are_dragged_by_the_mouse() {
        for grouping in [Grouping::Manual, Grouping::Repo] {
            let mut app = gpui::TestAppContext::single();
            let (root, cx, _sent) = manual_window(&mut app, 1400.);
            root.update(cx, |root, cx| root.pick_grouping(grouping, cx));
            let ids = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| -> Vec<String> {
                let groups = root.read_with(cx, shown_groups);
                groups.into_iter().map(|(id, _)| id).collect()
            };
            let before = ids(&root, cx);
            let grab = laid(&root, cx, format!("heading-{}", before[1])).center();
            let top = laid(&root, cx, format!("sortable-{}", before[0])).top() + px(4.);
            let shown = dragged(&root, cx, &before[1], grab, top);
            assert!(near(shown, top), "{grouping:?}: {shown:?}, not {top:?}");
            let mut after = before.clone();
            after.swap(0, 1);
            assert_eq!(ids(&root, cx), after, "{grouping:?}");
            root.read_with(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                assert_eq!(saved(&path).group_order[&grouping], after);
                assert!(
                    root.sidebar_view.read(cx).placing.is_empty(),
                    "no row went under another heading"
                );
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
        }

        let mut app = gpui::TestAppContext::single();
        let (root, cx, _sent) = manual_window(&mut app, 1400.);
        root.update(cx, |root, cx| root.pick_grouping(Grouping::Repo, cx));
        let b = laid(&root, cx, format!("sortable-{}", worktree::key("m1", "/b")));
        let top = b.top() + px(4.);
        let shown = dragged_row(&root, cx, "/c", top);
        assert!(near(shown, top), "{shown:?}, not {top:?}");
        root.read_with(cx, |root, cx| {
            let rows: Vec<Vec<String>> = shown_groups(root, cx).into_iter().map(|(_, rows)| rows).collect();
            assert!(rows.contains(&vec!["/c".to_owned(), "/b".to_owned()]), "{rows:?}");
            std::fs::remove_dir_all(root.path.as_ref().unwrap().parent().unwrap()).unwrap();
        });
    }

    /// A gasho-hub on this computer, `root` connected to it, telling the first `messages` sent to it.
    fn connected_hub(
        root: &mut Root,
        messages: usize,
        cx: &mut Context<Root>,
    ) -> (
        std::sync::mpsc::Receiver<serde_json::Value>,
        std::thread::JoinHandle<()>,
    ) {
        use std::{net::TcpListener, sync::mpsc, thread};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..messages {
                let wire: serde_json::Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            }
        });
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        let (connected_tx, connected_rx) = mpsc::channel();
        let client = ws::Client::start(
            &format!("http://{addr}"),
            &root.connection.connected_for_test().device,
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
        (sent_rx, server)
    }

    #[test]
    fn the_rows_selected_go_with_the_one_dropped_under_another_heading_and_stay_there_while_the_list_is_held() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                with_headings(root);
                root.pick_grouping(Grouping::Manual, cx);
                let (sent, server) = connected_hub(root, 2, cx);
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                root.sidebar_view.as_mut(cx).selection = HashSet::from([b.clone(), c.clone()]);
                root.hold_list(true, cx);
                root.reorder(
                    SortList::Moving,
                    moving(&[("h1", &[&a]), ("h2", &[&b]), (grouping::OTHER, &[&c])]),
                    cx,
                );
                let mut placed: Vec<(String, String)> = (0..2)
                    .map(|_| {
                        let wire = sent.recv_timeout(Duration::from_secs(5)).unwrap();
                        assert_eq!(wire["type"], "worktree.place");
                        (
                            wire["path"].as_str().unwrap().into(),
                            wire["heading"].as_str().unwrap().into(),
                        )
                    })
                    .collect();
                placed.sort();
                assert_eq!(placed, [("/b".into(), "h2".into()), ("/c".into(), "h2".into())]);
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/b", "/c"])])
                );
                root.hold_list(false, cx);
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/b", "/c"])])
                );

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
                server.join().unwrap();
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `moveRow`: once each of a drop is answered, those refused are told together, each reason once, and
    // stand where they were.
    #[test]
    fn the_rows_refused_of_a_drop_are_told_together_and_stand_where_they_were() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                with_headings(root);
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].worktree_headings.clear();
                }
                root.pick_grouping(Grouping::Manual, cx);
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                root.sidebar_view.as_mut(cx).selection = HashSet::from([b.clone(), c.clone()]);
                root.hold_list(true, cx);
                let dropped = |root: &mut Root, cx: &mut Context<Root>| {
                    let next = moving(&[("h1", &[&b]), ("h2", &[]), (grouping::OTHER, &[&a, &c])]);
                    root.reorder(SortList::Moving, next, cx);
                };
                let told = |root: &Root, cx: &App| {
                    root.sidebar_view
                        .read(cx)
                        .move_error
                        .as_ref()
                        .map(|(text, _)| text.to_string())
                };
                let before = groups_of(&[("h1", &[]), ("h2", &[]), (grouping::OTHER, &["/a", "/b", "/c"])]);
                assert_eq!(shown_groups(root, cx), before);

                // Not connected: neither is sent.
                dropped(root, cx);
                let error = told(root, cx).expect("why neither was sent");
                assert!(error.starts_with("「b」「c」を移せませんでした（"), "{error}");
                assert_eq!(shown_groups(root, cx), before);

                let (sent, server) = connected_hub(root, 4, cx);
                let answers = [
                    (
                        ["見出しがありません"; 2],
                        "「b」「c」を移せませんでした（見出しがありません）。",
                    ),
                    (
                        ["見出しがありません", "書き込めません"],
                        "「b」「c」を移せませんでした（見出しがありません、書き込めません）。",
                    ),
                ];
                for (reasons, sentence) in answers {
                    dropped(root, cx);
                    let asked: [serde_json::Value; 2] =
                        std::array::from_fn(|_| sent.recv_timeout(Duration::from_secs(5)).unwrap());
                    assert_eq!([&asked[0]["path"], &asked[1]["path"]], ["/b", "/c"]);
                    assert_eq!(
                        shown_groups(root, cx),
                        groups_of(&[("h1", &["/b", "/c"]), ("h2", &[]), (grouping::OTHER, &["/a"])])
                    );
                    // The answers come in another order.
                    for i in [1, 0] {
                        assert_eq!(told(root, cx), None, "one is not answered yet");
                        let refused = CommandResult {
                            ok: false,
                            error: Some(reasons[i].into()),
                            ..Default::default()
                        };
                        root.place_result(asked[i]["requestId"].as_str().unwrap(), &refused, cx);
                    }
                    assert_eq!(told(root, cx).as_deref(), Some(sentence));
                    assert_eq!(shown_groups(root, cx), before);
                }

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
                server.join().unwrap();
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_list_keeps_its_order_while_the_pointer_is_over_it_and_shows_the_latest_once_it_leaves() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let used = |root: &mut Root, index: usize, at: f64, status: SessionStatus| {
                    if let Screen::Connected(live) = &mut root.screen {
                        let session = &mut live.machines.list[0].sessions[index];
                        session.last_activity_at = Some(at);
                        session.status = status;
                    }
                };
                root.pick_grouping(Grouping::Flat, cx);
                root.sidebar_view.as_mut(cx).over_list = true;
                root.hold_list(true, cx);
                // /c is used and waits: its row stays where it was meanwhile.
                used(root, 2, 400., SessionStatus::Waiting);
                assert_eq!(order(root, cx), ["/a", "/b", "/c"]);
                root.hold_list(false, cx);
                assert_eq!(order(root, cx), ["/c", "/a", "/b"]);

                // Grouped by status: /b, waiting now, stays among those idle meanwhile, in its place. Every category
                // shows, an empty one too, as gasho-web's.
                root.pick_grouping(Grouping::Status, cx);
                root.hold_list(true, cx);
                used(root, 1, 500., SessionStatus::Waiting);
                let status = |waiting: &[&str], idle: &[&str]| {
                    groups_of(&[
                        ("waiting", waiting),
                        ("busy", &[]),
                        ("idle", idle),
                        ("offline", &[]),
                        ("none", &[]),
                    ])
                };
                assert_eq!(shown_groups(root, cx), status(&["/c"], &["/a", "/b"]));
                root.hold_list(false, cx);
                assert_eq!(shown_groups(root, cx), status(&["/b", "/c"], &["/a"]));
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_order_of_the_last_use_comes_back_and_the_folded_categories_stay_folded() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                root.pick_grouping(Grouping::Flat, cx);
                assert!(!root.has_order(Grouping::Flat, cx));
                root.reorder(SortList::Worktrees, moving_ids(&[&c, &b, &a]), cx);
                assert!(root.has_order(Grouping::Flat, cx));

                root.pick_grouping(Grouping::Repo, cx);
                assert!(!root.has_order(Grouping::Repo, cx));
                let ids =
                    |root: &Root, cx: &App| shown_groups(root, cx).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
                let last_used = ids(root, cx);
                let (ra, rb) = (last_used[0].clone(), last_used[1].clone());
                assert_eq!(shown_groups(root, cx)[1].1, ["/b", "/c"]);
                root.reorder(SortList::Groups, vec![rb.clone(), ra.clone()], cx);
                root.reorder(SortList::Rows(rb.clone()), moving_ids(&[&c, &b]), cx);
                assert_eq!(
                    shown_groups(root, cx),
                    [
                        (rb.clone(), vec!["/c".to_owned(), "/b".to_owned()]),
                        (ra.clone(), vec!["/a".to_owned()])
                    ]
                );
                root.toggle_fold_group(&ra, cx);
                assert!(root.has_order(Grouping::Repo, cx));
                // Opened again: the same order.
                root.restore_sidebar(saved(&path), cx);
                assert_eq!(ids(root, cx), [rb.clone(), ra.clone()]);
                assert_eq!(shown_groups(root, cx)[0].1, ["/c", "/b"]);

                root.reset_order(cx);
                assert!(!root.has_order(Grouping::Repo, cx));
                assert_eq!(ids(root, cx), last_used);
                let kept = saved(&path);
                assert!(kept.group_order.is_empty() && kept.row_order.is_empty());
                assert!(kept.folded_groups[&Grouping::Repo].contains(&ra));
                // The ungrouped order stays the ungrouped list's own.
                assert!(root.has_order(Grouping::Flat, cx));
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `remembered-worktrees.ts`: a worktree stays in the list once its sessions are gone, until it is
    // removed.
    #[test]
    fn a_worktree_whose_sessions_are_gone_stays_listed_as_the_app_opens_again_until_it_is_removed() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let snapshot = |sessions: serde_json::Value| {
                    ws::Event::Message(
                        serde_json::from_value(serde_json::json!({"type": "snapshot", "machines": [{
                            "id": "m1", "name": "box", "connected": true, "canRemoveWorktree": true,
                            "sessions": sessions,
                        }]}))
                        .unwrap(),
                    )
                };
                let listed = |root: &Root| -> Vec<String> {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    live.machines.list.worktrees().iter().map(|e| e.path.clone()).collect()
                };
                root.ws_event(
                    snapshot(serde_json::json!([
                        {"sessionId": "sw", "managed": true, "cwd": "/wt", "status": "idle", "lastActivityAt": 200.0,
                         "worktree": {"path": "/wt", "repo": "/repo", "branch": "wt"}},
                        {"sessionId": "sl", "managed": true, "cwd": "/loose", "status": "idle", "lastActivityAt": 100.0}
                    ])),
                    cx,
                );
                root.ws_event(snapshot(serde_json::json!([])), cx);
                assert_eq!(listed(root), ["/wt", "/loose"]);
                assert_eq!(
                    written(&path)["kept"]["worktrees"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|r| r["path"].as_str().unwrap())
                        .collect::<Vec<_>>(),
                    ["/wt", "/loose"]
                );

                // Opened again: the list gasho-hub sends lists them too.
                let mut again = root_for_test("m1", "sb", cx);
                again.restore_sidebar(saved(&path), cx);
                again.ws_event(snapshot(serde_json::json!([])), cx);
                assert_eq!(listed(&again), ["/wt", "/loose"]);

                root.open_worktree_remove(&worktree::key("m1", "/wt"), cx);
                let mut overlay = root.overlay.as_mut(cx);
                let Some(Dialog::WorktreeRemove(d)) = &mut overlay.dialog else {
                    panic!("the dialog to remove it opens");
                };
                d.busy = Some(Asked::for_test("r1"));
                drop(overlay);
                root.ws_event(
                    ws::Event::Message(
                        serde_json::from_value(serde_json::json!({
                            "type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true}
                        }))
                        .unwrap(),
                    ),
                    cx,
                );
                assert_eq!(listed(root), ["/loose"]);
                assert_eq!(saved(&path).kept.worktrees.len(), 1);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#1082: what gasho-daemon removed without this app, while it was closed or open, leaves the list and
    // the settings; a worktree whose folder is there stays.
    #[test]
    fn a_worktree_removed_outside_the_app_leaves_the_list_and_the_settings() {
        let (url, next) = super::super::test_hub::ws_hub(&["worktree.check"]);
        gpui_platform::headless().run(move |cx| {
            let mut settings = paired();
            let kept = ["/there", "/closed", "/open"]
                .map(|path| serde_json::json!({"machine": "m1", "path": path, "label": path, "git": true}));
            settings["sidebar"] = serde_json::json!({"kept": {"worktrees": kept}});
            let root = cx.new(|cx| saving_root(&settings, cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let hears = |root: &mut Root, message: serde_json::Value, cx: &mut Context<Root>| {
                    root.ws_event(ws::Event::Message(serde_json::from_value(message).unwrap()), cx);
                };
                let gone = |asked: &serde_json::Value, path: &str| {
                    serde_json::json!({
                        "type": "command.result", "requestId": asked["requestId"], "machine": asked["machine"],
                        "result": {"ok": true, "gone": [path]}
                    })
                };
                let rows = |root: &Root| -> Vec<String> {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    live.machines.list.worktrees().iter().map(|e| e.path.clone()).collect()
                };
                root.restore_sidebar(saved(&path), cx);
                connect_for_test(root, &url, cx);
                let snapshot = serde_json::json!({"type": "snapshot", "machines": [
                    {"id": "m1", "name": "box", "connected": true, "canCheckWorktrees": true, "sessions": []}
                ]});
                hears(root, snapshot, cx);
                for (removed, left) in [("/closed", vec!["/there", "/open"]), ("/open", vec!["/there"])] {
                    let asked = next();
                    assert_eq!(asked["machine"], "m1");
                    assert_eq!(asked["paths"].as_array().unwrap().len(), left.len() + 1);
                    hears(root, gone(&asked, removed), cx);
                    assert_eq!(rows(root), left);
                    let kept = saved(&path).kept.worktrees;
                    assert_eq!(kept.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), left);
                    // The next one is removed while the app is open.
                    hears(
                        root,
                        serde_json::json!({"type": "worktree.removed", "machine": "m1"}),
                        cx,
                    );
                }
                let asked = next();
                assert_eq!(asked["paths"], serde_json::json!(["/there"]));
                // The connection was lost before the answer came.
                root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
                hears(root, gone(&asked, "/there"), cx);
                assert_eq!(rows(root), ["/there"]);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#1082: another window of the same settings may have written since this one did.
    #[test]
    fn a_worktree_forgotten_is_alone_taken_off_the_settings_as_they_are_now() {
        gpui_platform::headless().run(|cx| {
            let row = |path: &str| serde_json::json!({"machine": "m1", "path": path, "label": path, "git": true});
            let mut settings = paired();
            settings["sidebar"] = serde_json::json!({"kept": {"worktrees": [row("/gone"), row("/there")]}});
            let root = cx.new(|cx| saving_root(&settings, cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.restore_sidebar(saved(&path), cx);
                settings["sidebar"] = serde_json::json!({
                    "folded": ["m1:/there"],
                    "kept": {"worktrees": [row("/another"), row("/gone"), row("/there")]}
                });
                std::fs::write(&path, serde_json::to_vec(&settings).unwrap()).unwrap();
                // Kept here alone: writing it failed.
                let unwritten = serde_json::from_value(row("/unwritten")).unwrap();
                root.sidebar_view.as_mut(cx).kept.worktrees.insert(0, unwritten);

                root.forget_worktrees(&[worktree::key("m1", "/gone")], cx);
                let now = saved(&path);
                assert_eq!(
                    now.kept.worktrees.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
                    ["/another", "/there"]
                );
                assert_eq!(now.folded, ["m1:/there"]);
                let kept = &root.sidebar_view.read(cx).kept.worktrees;
                assert_eq!(
                    kept.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
                    ["/unwritten", "/there"]
                );
                root.write_sidebar(cx).unwrap();
                assert!(saved(&path).kept.worktrees.iter().any(|r| r.path == "/unwritten"));
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_row_dropped_under_another_heading_is_put_there_on_gasho_hub() {
        use std::{net::TcpListener, sync::mpsc, thread, time::Duration};

        gpui_platform::headless().run(|cx| {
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
                    &root.connection.connected_for_test().device,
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
                let c = worktree::key("m1", "/c");
                // On the empty heading h2: it shows there at once, before gasho-hub answers.
                root.reorder(
                    SortList::Moving,
                    moving(&[("h1", &[&a]), ("h2", &[&b]), (grouping::OTHER, &[&c])]),
                    cx,
                );
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["type"], "worktree.place");
                assert_eq!(
                    (&wire["machine"], &wire["path"], &wire["heading"]),
                    (&"m1".into(), &"/b".into(), &"h2".into())
                );
                assert_eq!(
                    shown_groups(root, cx),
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
                assert_eq!(shown_groups(root, cx)[1].1, ["/b"]);

                // To 「その他」, before /c: put under none. Refused, it goes back.
                root.reorder(
                    SortList::Moving,
                    moving(&[("h1", &[]), ("h2", &[&b]), (grouping::OTHER, &[&a, &c])]),
                    cx,
                );
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["path"], "/a");
                assert!(wire.get("heading").is_none());
                assert_eq!(shown_groups(root, cx)[2].1, ["/a", "/c"]);
                let refused = CommandResult {
                    ok: false,
                    error: Some("見出しがありません".into()),
                    ..Default::default()
                };
                root.place_result(wire["requestId"].as_str().unwrap(), &refused, cx);
                assert_eq!(
                    shown_groups(root, cx),
                    groups_of(&[("h1", &["/a"]), ("h2", &["/b"]), (grouping::OTHER, &["/c"])])
                );
                // Told under the heading, as gasho-web's `moveRow`, and not in a band over every screen.
                assert_eq!(
                    root.sidebar_view
                        .read(cx)
                        .move_error
                        .as_ref()
                        .map(|(text, _)| text.as_str()),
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#950: the Reactions' stack folded is kept in the file, and opens so again; unfolded, the file
    // says nothing of it, as before.
    #[test]
    fn the_reactions_folded_survive_a_restart() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                assert!(!root.sidebar_view.read(cx).reactions_folded);
                root.toggle_fold_reactions(cx);
                assert!(saved(&path).reactions_folded);
                assert_eq!(written(&path)["reactionsFolded"], true);

                root.restore_sidebar(saved(&path), cx);
                assert!(
                    root.sidebar_view.read(cx).reactions_folded,
                    "folded when the app opens again"
                );
                root.toggle_fold_reactions(cx);
                assert!(!saved(&path).reactions_folded);
                assert!(written(&path).get("reactionsFolded").is_none());
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_grouping_and_each_modes_folds_survive_a_restart() {
        gpui_platform::headless().run(|cx| {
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

                root.restore_sidebar(kept, cx);
                assert_eq!(root.sidebar_view.read(cx).grouping, Grouping::Status);
                root.toggle_fold_group("idle", cx);
                root.pick_grouping(Grouping::Flat, cx);
                let kept = saved(&path);
                assert_eq!(kept.grouping, Grouping::Flat);
                assert_eq!(kept.folded_groups, [(Grouping::Repo, vec![repo.into()])].into());
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn opening_a_session_is_written() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let c = worktree::key("m1", "/c");
                root.open_session("m1", "sc", cx);
                let kept = saved(&path);
                assert_eq!(kept.last_opened.get(&c).map(String::as_str), Some("sc"));
                assert_eq!(kept.selected.as_deref(), Some(c.as_str()));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The worktrees selected together, in the order they show.
    fn selected(root: &Root, cx: &App) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.selected_worktrees(live, cx)
    }

    #[test]
    fn shift_selects_the_worktrees_from_the_one_opened_to_the_one_pressed() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let [a, b, c] = ["/a", "/b", "/c"].map(|p| worktree::key("m1", p));
                // sb's worktree /b is open: the range starts from it, and stays there for the next press with Shift.
                root.select_worktrees_to(&c, cx);
                assert_eq!(selected(root, cx), [b.clone(), c.clone()]);
                root.select_worktrees_to(&a, cx);
                assert_eq!(selected(root, cx), [a.clone(), b.clone()]);
                // The menu of one of them is theirs; that of another row is its own.
                let at = point(px(0.), px(0.));
                root.open_worktree_menu(&a, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktrees(keys), .. }) if *keys == [a.clone(), b.clone()]));
                root.open_worktree_menu(&c, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktree(key), .. }) if *key == c));

                // Pressed without Shift: they are let go, and a range starts from the one pressed.
                root.open_worktree(&c, cx);
                assert!(selected(root, cx).is_empty());
                root.select_worktrees_to(&a, cx);
                assert_eq!(selected(root, cx), [a.clone(), b.clone(), c.clone()]);
                root.clear_worktree_selection(cx);
                assert!(selected(root, cx).is_empty());
                // One alone has its own menu.
                root.select_worktrees_to(&c, cx);
                assert_eq!(selected(root, cx), std::slice::from_ref(&c));
                root.open_worktree_menu(&c, at, cx);
                assert!(matches!(&root.menu, Some(OpenMenu { menu: Menu::Worktree(key), .. }) if *key == c));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn renaming_the_worktrees_selected_shows_each_before_and_after_and_sends_only_once_applied() {
        use std::{net::TcpListener, sync::mpsc, thread, time::Duration};

        gpui_platform::headless().run(|cx| {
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
                let keys = selected(root, cx);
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
                    &root.connection.connected_for_test().device,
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

                let plan = |root: &Root, cx: &App, search: &str, replacement: &str| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let Some(Dialog::WorktreeNames(d)) = live.dialog(cx) else {
                        panic!("expected the renaming of the worktrees selected");
                    };
                    plan_names(live, d, search, replacement)
                        .into_iter()
                        .map(|p| (p.before, p.after))
                        .collect::<Vec<_>>()
                };
                let dialog = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    match live.dialog(cx) {
                        Some(Dialog::WorktreeNames(d)) => Some((d.busy.len(), d.failed.clone(), d.renamed.clone())),
                        Some(_) => panic!("another dialog is open"),
                        None => None,
                    }
                };
                let renamed = |name: &str| Renamed::Named(name.into());

                // Before and after, for each of them, before anything is sent.
                assert!(root.open_worktree_names(keys.clone(), cx));
                assert_eq!(
                    plan(root, cx, "feat-", ""),
                    [
                        ("feat-a".to_owned(), renamed("a")),
                        ("feat-b".to_owned(), renamed("b")),
                        ("c".to_owned(), Renamed::Unchanged)
                    ]
                );
                // Cancelled: nothing is sent (the first message gasho-hub gets is from the one applied below).
                root.set_value(NAMES_SEARCH, "feat-", cx);
                root.close_modal(cx);
                assert_eq!(dialog(root, cx), None);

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
                assert_eq!(dialog(root, cx).map(|d| d.0), Some(2));
                root.close_modal(cx);
                root.dialog_result(&requests[0], &ok, cx);
                assert_eq!(
                    dialog(root, cx).map(|d| d.0),
                    Some(1),
                    "it stays open while one is not answered"
                );
                root.dialog_result(&requests[1], &ok, cx);
                assert_eq!(dialog(root, cx), None);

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
                let (busy, failed, done) = dialog(root, cx).unwrap();
                assert_eq!(busy, 0);
                assert_eq!(
                    failed.get(&b).map(SharedString::as_str),
                    Some("名前を変えられませんでした: オフラインです")
                );
                assert_eq!(done, [a.clone()].into());
                assert_eq!(
                    plan(root, cx, "feat-", "")[0],
                    ("feat-a".to_owned(), Renamed::Unchanged)
                );
                assert_eq!(plan(root, cx, "feat-", "")[1], ("feat-b".to_owned(), renamed("b")));
                assert!(sent_rx.try_recv().is_err(), "nothing else was sent");

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_window_narrower_than_768_has_no_sidebar_beside_the_page() {
        assert!(is_narrow(767.));
        assert!(!is_narrow(768.));
        assert!(!is_narrow(1280.));
    }

    fn route(root: &Root) -> Route {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        live.route.clone()
    }

    #[test]
    fn the_sidebar_opens_over_a_narrow_window_and_closes_once_widened() {
        gpui_platform::headless().run(|cx| {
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's palette: every worktree, by last use, whatever the list is narrowed to or folds, then each session
    // started from Gasho in them (`shownSessions`), each saying where it is (`worktreeOrigin`, and the working server
    // of several).
    #[test]
    fn the_palette_offers_every_worktree_however_the_list_is_narrowed_or_folded_and_says_where_each_is() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                if let Screen::Connected(live) = &mut root.screen {
                    let mut machines = repo_machines();
                    machines[0].worktree_names.insert("/r1-wt".into(), "修正".into());
                    // Started outside Gasho in /r2.
                    let mut outside = machines[0].sessions[2].clone();
                    outside.session_id = "o1".into();
                    outside.managed = false;
                    machines[0].sessions.push(outside);
                    live.machines.list = machines.into();
                }
                root.pick_repo(Some(&worktree::key("m1", "/r2")), cx);
                root.toggle_fold_worktree(&worktree::key("m1", "/r1"), cx);
                assert_eq!(shown(root, cx), [("m1".to_owned(), "/r2".to_owned())]);

                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let rows: Vec<_> = root
                    .palette_entries(live, &root.lists(live, cx), cx)
                    .into_iter()
                    .filter(|e| !["操作", "ページ"].contains(&e.item.group.as_str()))
                    .map(|e| [e.item.group, e.item.label, e.item.description])
                    .collect();
                assert_eq!(
                    rows,
                    [
                        ["worktree", "s1", "gasho · box"],
                        ["worktree", "修正", "gasho · box · ブランチ s2"],
                        ["worktree", "s3", "Tools · box"],
                        ["worktree", "t1", "gasho · alpha"],
                        ["セッション", "r1", "s1 · box"],
                        ["セッション", "r1-wt", "修正 · box"],
                        ["セッション", "r2", "s3 · box"],
                        ["セッション", "r1", "t1 · alpha"],
                    ]
                    .map(|row| row.map(str::to_owned))
                );
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's palette dims a move past either end of the list, saying why.
    #[test]
    fn moving_past_either_end_of_the_list_is_dimmed_in_the_palette_saying_why() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let unavailable = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let entries = root.palette_entries(live, &root.lists(live, cx), cx);
                    [super::super::Command::Previous, super::super::Command::Next].map(|command| {
                        entries
                            .iter()
                            .find(|e| e.command == command)
                            .and_then(|e| e.unavailable.clone())
                    })
                };
                // On /b, between /a and /c.
                assert_eq!(unavailable(root, cx), [None, None]);
                root.open_worktree(&worktree::key("m1", "/a"), cx);
                assert_eq!(
                    unavailable(root, cx),
                    [Some("サイドバーの一番上の worktree です。".to_owned()), None]
                );
                root.open_worktree(&worktree::key("m1", "/c"), cx);
                assert_eq!(
                    unavailable(root, cx),
                    [None, Some("サイドバーの一番下の worktree です。".to_owned())]
                );
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_sidebar_command_opens_the_drawer_when_narrow_and_folds_or_unfolds_when_wide() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                let label = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    root.palette_entries(live, &root.lists(live, cx), cx)
                        .into_iter()
                        .find(|entry| matches!(entry.command, super::super::Command::Sidebar))
                        .unwrap()
                        .item
                        .label
                };

                root.sidebar.fit(768.);
                assert_eq!(label(root, cx), "サイドバーを畳む");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.collapsed);

                root.sidebar.fit(767.);
                assert_eq!(label(root, cx), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert_eq!(label(root, cx), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert!(root.sidebar.collapsed);

                root.sidebar.fit(768.);
                assert_eq!(label(root, cx), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(!root.sidebar.collapsed && !root.sidebar.drawer);
                std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn picking_a_row_in_the_drawer_opens_it_and_closes_the_drawer() {
        gpui_platform::headless().run(|cx| {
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
                assert!(trial::settings_shown(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn esc_closes_the_drawer_after_stopping_the_work_and_leaves_the_panel() {
        gpui_platform::headless().run(|cx| {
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
                assert_eq!(error, &*not_connected());

                // Once the session stopped, Esc closes the drawer, even from the message box, and the panel stays.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list[0].sessions[1].status = SessionStatus::Idle;
                assert!(root.escape_last(true, cx));
                assert!(!root.sidebar.drawer);
                assert!(root.panel == SidePanel::Graph { repo: None });
                // The panel in the conversation's place stays, as gasho-web's, whose Esc closes only the one beside it.
                assert!(!root.escape_last(true, cx));
                assert!(!root.escape_last(false, cx));
                assert!(root.panel == SidePanel::Graph { repo: None });
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn alt_up_and_down_move_the_row_or_heading_pressed_last_and_ctrl_alt_opens_the_next() {
        let keys = KeyBindings::default();
        let key = |s: &'static str| Keystroke::parse(s).unwrap();
        let sort_key = |key: &Keystroke| keys.sort_step(key);
        let worktree_key = |key: &Keystroke| {
            let action = keys.action(Stage::Window, key, false, false)?;
            action.as_any().downcast_ref().map(|StepWorktree(step)| *step)
        };
        assert_eq!(sort_key(&key("alt-up")), Some(-1));
        assert_eq!(sort_key(&key("alt-down")), Some(1));
        assert_eq!(worktree_key(&key("ctrl-alt-up")), Some(-1));
        assert_eq!(worktree_key(&key("ctrl-alt-down")), Some(1));
        // As gasho-web's: none with Shift (Ctrl+Alt+Shift+↑↓ moved the open worktree here before).
        for other in ["ctrl-alt-shift-up", "alt-shift-down", "ctrl-alt-left", "shift-up", "up"] {
            assert_eq!(worktree_key(&key(other)), None, "{other}");
        }
        for other in ["ctrl-alt-up", "alt-shift-up", "alt-left", "up"] {
            assert_eq!(sort_key(&key(other)), None, "{other}");
        }

        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                root.pick_grouping(Grouping::Flat, cx);
                let path = root.path.clone().unwrap();
                let c = worktree::key("m1", "/c");
                // Nothing pressed: the keys move nothing.
                assert!(!root.step_sorted(-1, cx));
                root.sidebar_view.as_mut(cx).focused = Some((SortList::Worktrees, c.clone()));
                assert_eq!(order(root, cx), ["/a", "/b", "/c"]);
                assert!(root.step_sorted(-1, cx));
                assert_eq!(order(root, cx), ["/a", "/c", "/b"]);
                assert!(root.step_sorted(-1, cx));
                // It stops at the ends.
                assert!(root.step_sorted(-1, cx));
                assert_eq!(order(root, cx), ["/c", "/a", "/b"]);
                let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);

                // A heading moves its category.
                root.pick_grouping(Grouping::Repo, cx);
                let ids =
                    |root: &Root, cx: &App| shown_groups(root, cx).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
                let (first, second) = (ids(root, cx)[0].clone(), ids(root, cx)[1].clone());
                root.sidebar_view.as_mut(cx).focused = Some((SortList::Groups, first.clone()));
                assert!(root.step_sorted(1, cx));
                assert_eq!(ids(root, cx), [second.clone(), first.clone()]);
                assert_eq!(saved(&path).group_order[&Grouping::Repo], [second, first]);
                // The ungrouped order stays the ungrouped list's.
                assert_eq!(saved(&path).order, keys);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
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
        assert_eq!(
            dots(&machines),
            [dot(rgb(AMBER), Ping::Pinging), dot(rgb(EMERALD), Ping::Still)]
        );
        // The session at rest in /a has one.
        machines.notifications = vec![
            serde_json::from_value(
                serde_json::json!({"id": "n1", "machine": "m1", "sessionId": "s2", "kind": "done", "title": "n1"}),
            )
            .unwrap(),
        ];
        assert_eq!(dots(&machines), [StatusDot::Bell, dot(rgb(EMERALD), Ping::Still)]);
        // Offline, the state is not known; what was not read stays so.
        serving(&mut machines, false);
        assert_eq!(dots(&machines), [StatusDot::Bell, dot(UNKNOWN_DOT(), Ping::Still)]);
        assert_eq!(status_color(WorktreeStatus::None), NEUTRAL_DOT(), "without sessions");
    }

    #[test]
    fn the_error_badge_opens_only_the_latest_failure_and_does_not_clear_the_tab_mark() {
        use gasho_gpui::state::{HubToClient, MachineHookEvent};
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let fail = |id: &str, at| HubToClient::Event {
            event: MachineHookEvent {
                machine: "m1".into(),
                session_id: id.into(),
                event: "StopFailure".into(),
                at,
                summary: Some("timeout".into()),
                ..Default::default()
            },
        };
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let mut another = live.machines.list[0].sessions[2].clone();
            another.session_id = "s4".into();
            live.machines.list[0].sessions.push(another);
            live.machines.apply(fail("s3", 1.));
            live.machines.apply(fail("s4", 2.));
            root.sidebar_shows(cx);
        });
        let key = worktree::key("m1", "/r2");
        root.update(cx, |root, cx| {
            root.selected = Some(key.clone());
            root.last_opened.insert(key.clone(), "s3".into());
            root.selected_tab = None;
            root.restore_selected(cx);
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            assert_eq!(live.open_session().unwrap().1.session_id, "s3");
            assert!(live.machines.seen_failures().is_empty());
        });
        let id = format!("worktree-failed-{key}");
        for expected in ["s4", "s3"] {
            let badge = laid(&root, cx, id.clone());
            if expected == "s4" {
                cx.simulate_mouse_move(badge.center(), None, gpui::Modifiers::none());
                cx.run_until_parked();
                cx.executor().advance_clock(Duration::from_millis(800));
                assert!(!said(&root, cx).contains(&"ブランチ s3".to_owned()));
                assert!(cx.debug_bounds("tooltip").is_some());
            }
            cx.simulate_click(badge.center(), gpui::Modifiers::none());
            cx.run_until_parked();
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let (machine, session) = live.open_session().unwrap();
                assert_eq!(session.session_id, expected);
                assert!(live.machines.stopped_by_error(machine, session));
                assert_eq!(
                    super::super::session_tabs::session_status_dot(machine, session, &Unread::of(&live.machines)),
                    StatusDot::Failed
                );
                assert!(live.machines.sidebar_failure(machine, session).is_none());
            });
        }
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let entry = live.machines.list.worktrees().iter().find(|w| w.key == key).unwrap();
            assert!(!live.machines.has_sidebar_failure_in(entry));
            live.machines.apply(fail("s3", 3.));
            root.mark_open_session_read(cx);
            root.sidebar_shows(cx);
        });
        laid(&root, cx, id);
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#1753: the row says 「エラー」 of one an error stopped; what was not read keeps its bell.
    #[test]
    fn a_worktree_with_a_session_an_error_stopped_says_so_and_has_no_green_dot() {
        let mut machines = gasho_gpui::state::Machines::default();
        machines.list = vec![
            serde_json::from_value::<MachineInfo>(serde_json::json!({
                "id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "cwd": "/a", "managed": true, "status": "idle"},
                    {"sessionId": "s2", "cwd": "/a", "managed": true, "status": "idle"}
                ]
            }))
            .unwrap(),
        ]
        .into();
        let shown = |machines: &gasho_gpui::state::Machines| {
            let unread = Unread::of(machines);
            let entry = &machines.list.worktrees()[0];
            (
                worktree_dot(entry, &unread),
                row_badge(entry, false, machines.has_sidebar_failure_in(entry), false),
            )
        };
        let still = StatusDot::Dot {
            color: rgb(EMERALD),
            ping: Ping::Still,
        };
        assert_eq!(shown(&machines), (still, None));

        machines.apply(gasho_gpui::state::HubToClient::Event {
            event: serde_json::from_value(
                serde_json::json!({"machine": "m1", "sessionId": "s1", "event": "StopFailure"}),
            )
            .unwrap(),
        });
        assert_eq!(shown(&machines), (StatusDot::Failed, Some("エラー".into())));

        machines.notifications = vec![
            serde_json::from_value(
                serde_json::json!({"id": "n1", "machine": "m1", "sessionId": "s1", "kind": "error", "title": "n1"}),
            )
            .unwrap(),
        ];
        assert_eq!(shown(&machines), (StatusDot::Bell, Some("エラー".into())));

        // Another that waits for an answer comes first, and one that works keeps its dot.
        machines.notifications.clear();
        machines.list[0].sessions[1].status = SessionStatus::Waiting;
        assert_eq!(shown(&machines).1, Some("確認".into()));
        machines.list[0].sessions[1].status = SessionStatus::Busy;
        let working = StatusDot::Dot {
            color: rgb(AMBER),
            ping: Ping::Pinging,
        };
        assert_eq!(shown(&machines), (working, Some("エラー".into())));

        machines.list[0].sessions[1].status = SessionStatus::Idle;
        machines.list[0].sessions[0].launched_by = Some(gasho_gpui::state::SessionParent {
            session_id: "s2".into(),
            cwd: "/a".into(),
        });
        assert_eq!(shown(&machines), (still, None));
        machines.list[0].sessions.pop();
        assert_eq!(shown(&machines), (StatusDot::Failed, Some("エラー".into())));
    }
}
