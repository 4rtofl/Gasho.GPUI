// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The left pane, as gasho-web's sidebar: the logo, the pages, the worktrees of all working servers (nested under the
//! worktree they were started from, narrowed to some repositories), and the button that folds it to its icons.

use crate::ui::theme::rgb;
use crate::ui::theme::{NEUTRAL_300, NEUTRAL_950};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::worktree::grouping::{Group, Grouping};
use gasho_gpui::worktree::{RepoChoice, Row, WorktreeEntry, WorktreeStatus};
use std::time::Duration;

use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, Bounds, BoxShadow, Context, Div, ElementId, FontWeight,
    HoverListenerMode, MouseButton, MouseDownEvent, Pixels, ScrollHandle, SharedString, Stateful, anchored, canvas,
    deferred, div, point, prelude::*, px, rgba,
};

use gasho_gpui::motion::{Tween, ease};

use super::anim::{self, GroupHoverExt, HoverColors, HoverColorsExt, Hovered, Slots, TransitionExt, Turn};
use super::icons::icon;
use super::session_tabs::Unread;
use super::theme::{
    AMBER, CARD, DESTRUCTIVE, EMERALD, FOREGROUND, NEUTRAL_400, NEUTRAL_DOT, Ping, RADIUS_LG, RADIUS_MD, SECONDARY,
    SIDEBAR_BG, SIDEBAR_BORDER, SUBTLE_FG, StatusDot, TwShadow, TwText, UNKNOWN_DOT, alpha, css_shadow, dot,
    status_dot,
};
use super::{Live, Root, Route, SidebarState};
use motion::{BADGE, Drawn, Motion, Part};
use sorting::SortList;

mod filter;
pub(super) mod heading;
pub(super) mod items;
pub(super) mod more;

pub(super) use heading::{Launching, launch_menu_items};
pub(super) mod motion;
pub(super) mod reactions;
pub(super) mod sorting;

pub const WIDTH: f32 = 248.;
pub const MIN_WIDTH: f32 = 200.;
pub const MAX_WIDTH: f32 = 360.;
/// What the sidebar leaves the window at its widest: the narrowest panel and a strip of the conversation beside it.
const LEAVES: f32 = super::dock_panel::MIN_WIDTH + super::dock_panel::CONVERSATION_MIN;
pub const COLLAPSED: f32 = 56.;
/// A window narrower than this has no sidebar beside the page, as gasho-web below `md`: the top bar opens it over the
/// page. The right panel lies over the conversation below 740 of room, so this leaves it as it is.
pub const NARROW: f32 = 768.;
/// The drawer's width, gasho-web's `w-[17rem]`, at most 85% of the window.
const DRAWER_WIDTH: f32 = 272.;
/// The top bar's height, gasho-web's `h-12`.
const TOP_BAR: f32 = 48.;
/// The height the list keeps at least, for about 4 rows, or else the part of the sidebar that stays scrolls with it as
/// one (gasho-web's `LIST_MIN`): a low window, or many pages of plugins, leaves none of it out of reach.
pub const LIST_MIN: f32 = 144.;
/// How far down the list is scrolled for the part of the sidebar that stays to cast its shadow on it.
const SCROLLED: f32 = 2.;
/// How far below the part that stays its shadow reaches: 8 down, 12 in and 3σ of 8 out.
const SCROLLED_REACH: f32 = 24.;
/// The height of the box casting that shadow, whose top edge is too far up to cast any of it.
const SCROLLED_CASTER: f32 = 64.;

/// neutral-400: the text of a row that is not the open one.
pub(super) fn row_text() -> gpui::Rgba {
    NEUTRAL_400()
}
/// neutral-900: the ground of a row under the mouse.
const ROW_HOVER: u32 = 0x171717;
/// White at 4.5% and its ring at 25%: a row selected together with others, as Web marks it.
const SELECTED_BG: u32 = 0xffffff0b;
const SELECTED_RING: u32 = 0xffffff40;
/// `dark:text-amber-400` of a section's notice.
const SECTION_NOTICE: u32 = 0xffb900;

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
    /// The order shown is one dragged into: 「最後に使った順に戻す」 shows.
    pub ordered: bool,
}

/// 端末's badge: gasho-daemon on a working server, or the Gasho server itself, can be updated (gasho-web's
/// `updateToTell`, `hubUpdateToTell`).
fn devices_badge(live: &Live) -> Option<String> {
    (!gasho_gpui::bulk_update::targets(&live.machines).is_empty()).then(|| "更新".to_owned())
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
        let narrowed: Vec<&str> = self
            .repos
            .iter()
            .filter(|c| self.narrowed.contains(&c.key))
            .map(|c| c.name.as_str())
            .collect();
        if narrowed.is_empty() {
            "worktree".to_owned()
        } else {
            format!("worktree · {}", narrowed.join("、"))
        }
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
    icon(name, 18., rgb(if active { FOREGROUND() } else { row_text() }))
        .group_hover_now(ROW, |icon| icon.text_color(FOREGROUND()))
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

    /// For the rows of an item drawn over the others, when `raised` ([`super::sortable::Sorter::raised`]): they draw
    /// their moving parts themselves, as a layer is drawn before them.
    fn raised(self, raised: bool) -> Self {
        if raised { Self { over: None, ..self } } else { self }
    }
}

/// The logo, and the list: the pages, the worktrees' title, and the worktrees.
fn render_list(
    live: &Live,
    state: &SidebarState,
    shown_reactions: Option<&super::reactions::Reactions>,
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
    let open_page = route_page(&live.route);
    let row = |id: SharedString, label: &'static str, name: &'static str, active: bool, badge: Option<String>| {
        item_row(id, Part::Fixed, active, collapsed.then(|| label.into()), motion, cx)
            .child(slot(row_icon(name, active)))
            .when(labelled, |b| {
                b.child(div().flex_1().min_w_0().truncate().opacity(labels).child(label))
            })
            .when(!collapsed, |b| b.when_some(badge, |b, badge| b.child(count(badge))))
    };
    // In the order set, without those hidden in 「その他のツール」 (the Beta feature `sidebar-items`).
    let items = items::items(live);
    let page = |item: &items::Item| {
        let open = item.open.clone();
        row(
            format!("nav-{}", item.page).into(),
            item.label,
            item.icon,
            open_page == Some(item.page),
            item.badge.clone(),
        )
        .on_click(cx.listener(move |this, _, _, cx| this.open_sidebar_item(open.clone(), cx)))
    };
    let more = (!items.hidden.is_empty()).then(|| {
        more::render(
            more::More {
                items: &items,
                picked: items.hides(open_page),
                open: state.more_open,
                below: state.narrow,
                highlight: state.more_highlight,
                collapsed,
                labelled,
                labels,
            },
            motion,
            cx,
        )
    });
    let pages = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_2()
        .pt_2()
        .child(motion.marks(Part::Fixed))
        .children(items.shown.iter().map(page))
        .children(more)
        .child(
            row(
                "nav-settings".into(),
                "設定",
                "settings",
                open_page == Some("settings"),
                None,
            )
            .on_click(cx.listener(|this, _, _, cx| this.pick_page(Route::Settings, cx))),
        )
        // The drawer has no foot: アカウント is the last of its pages, and opens the accounts' screen (gasho-web's on a
        // phone).
        .when(state.narrow, |b| {
            let login = super::accounts::needs_login(&live.machines.list, super::accounts::unified());
            b.child(
                row(
                    "nav-accounts".into(),
                    "アカウント",
                    "circle-user-round",
                    open_page == Some("accounts"),
                    None,
                )
                .when(login, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "nav-accounts-login".into())
                            .flex_none()
                            .child(count("要ログイン")),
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
                motion,
                cx,
            ))
        });
    // The heading 「Reactions」 and its stack, between the pages and the list's heading.
    let reaction_section = shown_reactions
        .filter(|_| !collapsed)
        .map(|r| reactions::section(live, r, open_page == Some("automations"), state.reactions_folded, cx));
    let heading = if collapsed {
        // gasho-web's `mx-2.5` in the list's `px-2`, which this lies out of.
        div()
            .debug_selector(|| "list-title-divider".into())
            .mx(px(18.))
            .my_2()
            .h(px(1.))
            .bg(SIDEBAR_BORDER())
            .into_any_element()
    } else {
        let title = list.title();
        let filter = state.filter_open.then_some(filter::Filter {
            choices: list.repos,
            narrowed: list.narrowed,
            several: list.several,
            grouping: list.grouping,
            manual_offered: list.manual_offered,
            nested: !state.unnested,
            // The sidebar of a narrow window is the drawer.
            below: state.narrow,
            window_height: state.window_height,
            highlight: state.filter_highlight,
        });
        // The fixed part's `space-y-1` below the pages.
        div()
            .debug_selector(|| "list-title".into())
            .relative()
            .flex()
            .items_center()
            .gap_1()
            .mt_1()
            .pt_4()
            .pb_1()
            .pl(px(18.))
            .pr(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .tw_text_xs()
                    .text_color(SUBTLE_FG())
                    .child(title),
            )
            // Bright while the list is narrowed or grouped, as gasho-web's.
            .child(filter::button(
                !list.narrowed.is_empty() || list.grouping != Grouping::Flat,
                filter,
                cx,
            ))
            .child(
                section_button("repo-clone", "book-open", false, false).on_click(cx.listener(|this, _, window, cx| {
                    this.close_drawer(cx);
                    this.open_clone(window, cx);
                })),
            )
            .when(list.ordered, |b| {
                b.child(
                    section_button("order-reset", "list-restart", false, false)
                        .on_click(cx.listener(|this, _, _, cx| this.reset_order(cx))),
                )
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
                .mt(px(2.))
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
    let shown = list.shown(|sorted| state.sort.order(sorted));
    let generation = shown.generation;
    // A row at the top with those nested under it, dragged as one in `sorted`, if it can be.
    state.reveal.open_row.set(None);
    let block = |rows: &[Row], sorted: Option<SortList>, look: Look| -> AnyElement {
        let key = list.entries[rows[0].index].key.clone();
        let look = look.raised(sorted.as_ref().is_some_and(|sorted| state.sort.raised(sorted, &key)));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(nest(rows, list.entries, look.collapsed, &mut |r| {
                let row = render_row(&list, r, look, several, &unread, cx);
                if list.open == Some(list.entries[r.index].key.as_str()) {
                    state.reveal.at_open_row(row)
                } else {
                    row
                }
            }));
        match sorted {
            Some(sorted) => sortable(state, sorted, key, generation, true, body, cx),
            None => body.into_any_element(),
        }
    };
    let together = state.together;
    let rows = div()
        .id("worktrees")
        .debug_selector(|| "worktrees".into())
        .when(!together, |b| {
            b.track_scroll(&state.list_scroll)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
        })
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_2()
        .pt(px(2.))
        .pb_2()
        // Empty, it says nothing, as gasho-web's.
        .child(motion.marks(Part::List))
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
                let look = look.raised(state.sort.raised(&SortList::Groups, &id));
                let body = div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(heading::render(group, first, list.entries, live, look, cx))
                    .children(rows.iter().map(|rows| block(rows, sorted.clone(), look)));
                sortable(state, SortList::Groups, id, generation, false, body, cx)
            }))
        })
        .child(state.reveal.open_in_view(list.open, &state.list_scroll));
    let scrolled = !together && -f32::from(state.list_scroll.offset().y) > SCROLLED;
    // The part that stays's height, then the list's room under it, as laid out.
    let stays = Rc::new(Cell::new(0.));
    let measured = stays.clone();
    let fixed = div()
        .debug_selector(|| "sidebar-fixed".into())
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .child(pages)
        .children(reaction_section)
        .child(heading)
        .children(notice)
        .child(
            canvas(
                move |bounds, _, _| measured.set(f32::from(bounds.size.height)),
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );
    let root = cx.entity().downgrade();
    let room = canvas(
        move |bounds, _, cx| {
            let low = f32::from(bounds.size.height) - stays.get() < LIST_MIN;
            if low != together {
                cx.defer(move |cx| {
                    root.update(cx, |root, cx| {
                        root.sidebar.together = low;
                        cx.notify();
                    })
                    .ok();
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0();
    div().flex_1().min_h_0().flex().flex_col().child(header).child(
        list_area("sidebar-list", true, cx)
            .debug_selector(|| "sidebar-list".into())
            .on_mouse_down_out(cx.listener(|this, _, _, _| this.sidebar.focused = None))
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(together, |b| b.track_scroll(&state.list_scroll).overflow_y_scroll())
            .child(fixed)
            .child(
                div()
                    .relative()
                    .when(!together, |b| b.flex_1().min_h_0())
                    .flex()
                    .flex_col()
                    .child(rows)
                    .child(scrolled_edge(scrolled)),
            )
            .child(room),
    )
}

/// The line and the shadow gasho-web's part of the sidebar that stays casts on the list while some of it is scrolled
/// under it (`dark:shadow-[0_1px_0_rgba(255,255,255,0.07),0_8px_16px_-12px_rgba(0,0,0,0.25)]`, over
/// `transition-shadow`): drawn over the list's top, which that part ends at, as a box-shadow lies over what follows.
fn scrolled_edge(scrolled: bool) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(SCROLLED_REACH))
        .overflow_hidden()
        .with_transition(
            "scrolled",
            f32::from(u8::from(scrolled)),
            Tween::TRANSITION,
            |edge, shown| {
                let shadows = scrolled_shadows(shown);
                #[cfg(all(test, target_os = "linux"))]
                tests::SCROLLED_SHADOWS.set(shadows.clone());
                // A box above the list, tall enough for its bottom edge alone to cast a shadow into it.
                edge.when(shown > 0., |edge| {
                    edge.child(
                        div()
                            .debug_selector(|| "sidebar-scrolled".into())
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(-SCROLLED_CASTER))
                            .h(px(SCROLLED_CASTER))
                            .shadow(shadows),
                    )
                })
            },
        )
}

/// [`scrolled_edge`]'s shadows, `shown` of the way in.
fn scrolled_shadows(shown: f32) -> Vec<BoxShadow> {
    // `dark:shadow-[0_1px_0_rgba(255,255,255,0.07),0_8px_16px_-12px_rgba(0,0,0,0.25)]`, the first drawn over the other.
    [
        css_shadow(0., 8., 16., -12., alpha(0x000000, 0x40)),
        css_shadow(0., 1., 0., 0., alpha(0xffffff, 0x12)),
    ]
    .into_iter()
    .map(|shadow| BoxShadow {
        color: shadow.color.opacity(shown),
        ..shadow
    })
    .collect()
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
                *revealed.borrow_mut() = open.clone();
            },
            |_, _, _, _| {},
        )
        .flex_none()
        .h_0()
    }
}

/// `body`, the item `id` of the list `sorted`, which a press on it drags (or, without `press`, a press on a part of it
/// that says so). Lifted, it shows on a card with a shadow and a ring, as gasho-web's.
fn sortable(
    state: &SidebarState,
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
                    .border_color(alpha(0xffffff, 0x1a)),
            )
        })
        .when(press, |b| {
            b.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.press_sorted(pressed.0.clone(), &pressed.1, event.position)
                }),
            )
        });
    state.sort.item(sorted, id, generation, body).into_any_element()
}

/// The sidebar, drawn at `place`. `settings`, while the settings are open in categories, takes the place of the logo,
/// the pages and the worktrees.
#[allow(clippy::too_many_arguments)]
pub fn render(
    live: &Live,
    state: &SidebarState,
    reactions: &super::reactions::Reactions,
    list: List,
    place: Place,
    accounts_open: bool,
    settings: Option<AnyElement>,
    cx: &Context<Root>,
) -> Div {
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
            let shown = super::reactions::shown(live).then_some(reactions);
            render_list(live, state, shown, list, look, cx).into_any_element()
        }
    };
    // gasho-web's foot holds the アカウント button alone: the sidebar folds with ⌘B and ⌘K's palette. The drawer has
    // none: its pages end with アカウント.
    let footer = drawer.is_none().then(|| {
        div()
            .flex_none()
            .border_t_1()
            .border_color(SIDEBAR_BORDER())
            .p_2()
            .child(
                button_row("sidebar-accounts", accounts_open)
                    .debug_selector(|| "sidebar-accounts".into())
                    .relative()
                    .child({
                        let at = state.tip.accounts.clone();
                        canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                            .absolute()
                            .inset_0()
                    })
                    // gasho-web's `AccountsButton`: not while its menu is open.
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        let tip = &mut this.sidebar.tip;
                        if *over && collapsed && !accounts_open {
                            tip.show(Some("アカウント".into()), tip.accounts.get());
                        } else {
                            tip.go();
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(row_icon("circle-user-round", accounts_open))
                            .when(
                                super::accounts::needs_login(&live.machines.list, super::accounts::unified()),
                                |b| {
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
                                },
                            ),
                    )
                    .when(!collapsed, |b| b.child("アカウント"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sidebar.tip.go();
                        this.toggle_accounts(cx);
                    })),
            )
    });

    div()
        .relative()
        .w(px(width))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .overflow_hidden()
        .border_r_1()
        .border_color(SIDEBAR_BORDER())
        .bg(SIDEBAR_BG())
        .tw_text_sm()
        .child(content)
        .children(footer)
        .children(state.tip.render())
}

/// What the top bar shows beside the button that opens the sidebar, as gasho-web's on a phone.
pub enum TopBar {
    Logo,
    /// The session on the page: its name and its state, and, at the bar's right, the header's toggle.
    Session {
        name: SharedString,
        state: AnyElement,
        toggle: AnyElement,
    },
    /// The heading of the panel that takes the page's place ([`super::dock_panel::Heading::in_top_bar`]).
    Panel(AnyElement),
}

/// The bar over the page while the window is narrow, as gasho-web's on a phone (`md:hidden`): the button that opens the
/// sidebar over the page, what `shows`, and 「再接続中…」 while the connection is down (`connected`: up).
pub fn render_top_bar(connected: bool, shows: TopBar, cx: &Context<Root>) -> impl IntoElement + use<> {
    let bar = div()
        .debug_selector(|| "top-bar".into())
        .h(px(TOP_BAR))
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .border_b_1()
        .border_color(SIDEBAR_BORDER())
        .child(
            div()
                .id("sidebar-open")
                .debug_selector(|| "sidebar-open".into())
                .flex_none()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.open_drawer(cx)))
                // `dark:text-neutral-400 transition-colors dark:hover:bg-neutral-800 dark:hover:text-white`.
                .hover_along(|b, along| {
                    b.bg(anim::mix_oklab(alpha(SECONDARY(), 0).into(), SECONDARY().into(), along))
                        .child(icon(
                            "panel-left",
                            18.,
                            anim::mix_oklab(row_text().into(), rgb(0xffffff).into(), along),
                        ))
                }),
        );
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
            .child(div().debug_selector(|| "top-bar-state".into()).flex_none().child(state)),
            Some(toggle),
        ),
        TopBar::Panel(heading) => (bar.child(heading), None),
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
                .child("再接続中…"),
        )
    })
    .children(toggle.map(|toggle| {
        div()
            .flex_none()
            .mr(px(-4.))
            .when(connected, |b| b.ml_auto())
            .child(toggle)
    }))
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
                .bg(alpha(NEUTRAL_950(), 0x66))
                .opacity(backdrop)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_drawer(cx))),
        )
        .child(
            div()
                .id("drawer-panel")
                .absolute()
                .top_0()
                .left(px(-(1. - shown) * width))
                .h_full()
                // A press in it is not one on the backdrop, which closes it.
                .occlude()
                .shadow(TwShadow::Xl2.layers())
                .child(sidebar),
        )
}

/// Which page of the sidebar a route is, if one.
fn route_page(route: &Route) -> Option<&'static str> {
    match route {
        Route::Home => Some("home"),
        Route::Devices => Some("devices"),
        Route::Plugins => Some("plugins"),
        Route::Automations => Some("automations"),
        Route::Beta => Some("beta"),
        Route::Settings => Some("settings"),
        Route::Accounts => Some("accounts"),
        Route::Session { .. } | Route::Worktree { .. } => None,
        #[cfg(feature = "just-chat")]
        Route::JustChat => Some("chat"),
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
        .text_color(rgb(if active { FOREGROUND() } else { row_text() }))
}

/// A row of the sidebar's top or foot, the open one and the hovered one on the same ground of their own (gasho-web's
/// `AccountsButton`, `data-[state=open]:bg-neutral-900`).
pub(super) fn button_row(id: impl Into<ElementId>, active: bool) -> Hovered<Stateful<Div>> {
    nav_row(id, active)
        .when(active, |b| b.bg(rgb(ROW_HOVER)))
        .hover_now(move |b| {
            if !active {
                b.bg(rgb(ROW_HOVER)).text_color(FOREGROUND())
            } else {
                b
            }
        })
}

/// A row of the sidebar's list, `id` in `part`. Its part's highlight goes under it as the mouse comes over it, and
/// the ground glides to it once it is picked (`active`), after which it is its own.
/// A row of the sidebar, `id`, with `tip` beside it under the pointer ([`Tip`]).
pub(super) fn item_row(
    id: impl Into<ElementId>,
    part: Part,
    active: bool,
    tip: Option<SharedString>,
    motion: &Motion,
    cx: &Context<Root>,
) -> Hovered<Stateful<Div>> {
    let id = id.into();
    let gliding = active && motion.pick(&id);
    let hovered = id.clone();
    nav_row(id.clone(), active)
        .when(active && !gliding, |b| b.bg(SECONDARY()))
        .hover_now(move |b| if !active { b.text_color(FOREGROUND()) } else { b })
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        // Not while a row is dragged, as gasho-web's.
        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
            let sidebar = &mut this.sidebar;
            if *over && !cx.has_active_drag() && !sidebar.sort.dragging() {
                sidebar.motion.hover(Some(hovered.clone()));
                sidebar.tip.show(tip.clone(), sidebar.motion.laid(&hovered));
                cx.notify();
            }
        }))
        .child(motion.lay(id, part))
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

/// The sidebar's list, `id`, of the rows of [`item_row`]: the mouse leaving it fades the highlights where they are.
/// With `holds`, the worktrees in it keep their order while the mouse is over it ([`Root::sorting_frame`]).
pub(super) fn list_area(id: &'static str, holds: bool, cx: &Context<Root>) -> Stateful<Div> {
    div()
        .id(id)
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
            if holds && this.sidebar.over_list != *over {
                this.sidebar.over_list = *over;
                cx.notify();
            }
            if !*over {
                this.sidebar.motion.hover(None);
                this.sidebar.tip.go();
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
        .rounded(px(RADIUS_MD))
        .bg(SECONDARY())
        .text_size(px(11.))
        .tabular_nums()
        .text_color(NEUTRAL_300())
        .child(label.into())
        .with_animation("badge", BADGE.animation(), |badge, opacity| badge.opacity(opacity))
}

/// A button at the right of a section's title (gasho-web's `SECTION_BUTTON`): its icon bright while it is `on`, and
/// under the pointer, on a ground that comes in, unless `still`, as gasho-web's while its menu is open (Radix's modal
/// menu leaves the page out of the pointer's reach).
fn section_button(id: &'static str, name: &'static str, on: bool, still: bool) -> Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id(id)
        .flex_none()
        .size(px(24.))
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

fn render_row(list: &List, row: &Row, look: Look, several: bool, unread: &Unread, cx: &Context<Root>) -> AnyElement {
    let entry = &list.entries[row.index];
    let style = RowStyle {
        open: list.open == Some(entry.key.as_str()),
        selected: list.selection.contains(&entry.key),
        dot: worktree_dot(entry, unread),
        several,
        grouping: list.grouping,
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
    let (collapsed, labels) = (look.collapsed, look.labels);
    let root = cx.entity();
    canvas(
        move |bounds, window, cx| {
            if !window.content_mask().bounds.intersects(&bounds) {
                return None;
            }
            let mut body = root.update(cx, |root, cx| {
                let look = Look {
                    collapsed,
                    labels,
                    motion: &root.sidebar.motion,
                    over: over.as_ref(),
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
    dot: StatusDot,
    several: bool,
    grouping: Grouping,
}

fn row_body(entry: &WorktreeEntry, row: &Row, look: Look, style: RowStyle, cx: &Context<Root>) -> AnyElement {
    let collapsed = look.collapsed;
    let RowStyle {
        open,
        selected,
        dot,
        several,
        grouping,
    } = style;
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
    // Folded, its name and its line; open, the branch of one that has a name (gasho-web's `worktreeOrigin`).
    let tip = if collapsed {
        Some(match &description {
            Some(description) => format!("{} · {description}", entry.title()),
            None => entry.title().to_owned(),
        })
    } else {
        entry.name.as_ref().map(|_| entry.origin())
    };
    let button = item_row(id, Part::List, open, tip.map(Into::into), look.motion, cx)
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
                    .bg(rgba(SELECTED_BG))
                    .border_1()
                    .border_color(rgba(SELECTED_RING)),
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
                    .child(div().truncate().child(entry.title().to_owned()))
                    .when_some(description, |b, description| {
                        b.child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(SUBTLE_FG())
                                .child(description),
                        )
                    }),
            )
        })
        .when(!collapsed, |b| b.when_some(badge, |b, badge| b.child(count(badge))))
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            if this.sidebar.sort.swallows_click() {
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
                    .id(SharedString::from(format!("fold-{}", entry.key)))
                    .debug_selector({
                        let key = entry.key.clone();
                        move || format!("fold-{key}")
                    })
                    .w(px(16.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover_group(FOLD)
                    .child(fold_chevron(row.folded))
                    .tooltip(super::tooltip::text(if row.folded { "開く" } else { "畳む" }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.sidebar.sort.swallows_click() {
                            this.toggle_fold_worktree(&key, cx);
                        }
                        cx.stop_propagation();
                    })),
            )
    });
    div().relative().child(button).children(fold).into_any_element()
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
    use std::time::{Duration, Instant};

    use gasho_gpui::config;
    use gasho_gpui::state::{CommandResult, MachineInfo, SessionStatus};
    use gasho_gpui::worktree::{self, grouping};
    use gasho_gpui::ws;
    use gpui::{Entity, Keystroke, MouseMoveEvent, Point, point};

    use gasho_gpui::worktree::Renamed;

    use super::super::dialogs::{Dialog, Menu, OpenMenu, plan_names};
    use super::super::tests::root_for_test;
    use super::super::{NAMES_SEARCH, Screen, SidePanel, sort_key, worktree_key};
    use super::*;
    use crate::ui::resize_edge::Pane;

    thread_local! {
        /// The shadows the part of the sidebar that stays cast on the list, as drawn last.
        pub(in crate::ui) static SCROLLED_SHADOWS: RefCell<Vec<BoxShadow>> = RefCell::default();
    }

    /// The paths of the rows of each category of the sidebar as it shows now, by the category's id.
    fn shown_groups(root: &Root) -> Vec<(String, Vec<String>)> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let entries = root.sidebar_entries(live, &root.narrowed(live));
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

    fn order(root: &Root) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.arranged(live).into_iter().map(|e| e.path).collect()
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
                root.update(cx, |root, _| {
                    root.restore_sidebar(kept);
                    assert_eq!(root.sidebar.width, opened, "{width:?}");
                    assert!(
                        !root.sidebar.collapsed,
                        "folded in a file written before, it opens unfolded"
                    );
                    assert_eq!(root.sidebar.repos, ["ra".to_owned()].into());
                    assert_eq!(root.sidebar.order, ["k2", "k1"]);
                    assert_eq!(root.sidebar.folded, ["k1".to_owned()].into());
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn its_own_width_is_not_written() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| saving_root(&paired(), cx).0);
            root.update(cx, |root, cx| {
                let path = root.path.clone().unwrap();
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar);
                root.toggle_nesting(cx);
                assert_eq!(written(&path)["unnested"], true);
                assert!(written(&path)["width"].is_null());
                assert_eq!(saved(&path).width, None);

                // A width brought within bounds when the app opened is written as it is now.
                let mut json = paired();
                json["sidebar"] = serde_json::json!({"width": 1000});
                let path = config_file(&json);
                root.path = Ok(path.clone());
                root.restore_sidebar(config::load(&path).unwrap().unwrap().sidebar);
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
                root.keep_sidebar();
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
                root.restore_sidebar(saved(&path));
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

    fn shown(root: &Root) -> Vec<(String, String)> {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        root.lists(live)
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
                    shown(root),
                    [pair("m1", "/r1"), pair("m1", "/r1-wt"), pair("m1", "/r2")]
                );
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let lists = root.lists(live);
                assert_eq!(root.shown_list(live, &lists).title(), "worktree · gasho、Tools");
                root.pick_repo(Some(&r1), cx);
                assert_eq!(saved(&path).repos, [r2.as_str()]);

                // Picked before, a repository no worktree is in, or one of a file written by name, narrows nothing, and
                // goes once another is checked.
                root.sidebar.repos = ["gone".to_owned(), "gasho".to_owned()].into();
                assert_eq!(shown(root).len(), 4);
                root.pick_repo(Some(&r1), cx);
                assert_eq!(saved(&path).repos, [r1.as_str()]);
                root.pick_repo(None, cx);
                assert!(saved(&path).repos.is_empty());

                // Its worktree removed, the list narrowed to /r2 shows them all.
                root.pick_repo(Some(&r2), cx);
                assert_eq!(shown(root), [pair("m1", "/r2")]);
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].sessions.retain(|s| s.session_id != "s3");
                }
                root.forget_worktree(&r2);
                assert_eq!(shown(root).len(), 3);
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
                let nested = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let lists = root.lists(live);
                    lists.rows.iter().filter(|r| r.under.is_some()).count()
                };
                assert_eq!(nested(root), 1, "/r1-wt under /r1");
                root.toggle_nesting(cx);
                assert_eq!(nested(root), 0);
                assert_eq!(written(&path)["unnested"], true);
                root.toggle_nesting(cx);
                assert_eq!(nested(root), 1);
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
        let open = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.sidebar.filter_open);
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
        assert!(open(cx) && root.read_with(cx, |root, _| root.sidebar.unnested));
        let by_repo = at(cx, "group-repo").unwrap().center();
        press(cx, by_repo);
        assert!(!open(cx));
        assert_eq!(root.read_with(cx, |root, _| root.sidebar.grouping), Grouping::Repo);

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
            root.sidebar.grouping = grouping;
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
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let mut machines = live.machines.list.to_vec();
            machines[1].agents =
                serde_json::from_value(serde_json::json!({"claude": {"status": "loginRequired"}})).unwrap();
            live.machines.list = machines.into();
            root.sidebar.move_error = Some(("移せませんでした".into(), Task::ready(())));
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

    /// Where the row `id` was laid out in the last frame.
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
        let laid_accounts = root.read_with(cx, |root, _| {
            root.sidebar.motion.laid(&SharedString::from("nav-accounts").into())
        });
        assert!(laid_accounts.is_none(), "not among the pages");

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
        root.read_with(cx, |root, _| {
            assert!(!root.accounts.open);
            assert_eq!(route(root), Route::Accounts);
        });
    }

    fn laid(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, id: String) -> Bounds<Pixels> {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        root.read_with(cx, |root, _| {
            root.sidebar.motion.laid(&SharedString::from(id.clone()).into())
        })
        .unwrap_or_else(|| panic!("{id} is laid out"))
    }

    fn tip(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| {
            root.sidebar.tip.shown.as_ref().map(|(label, _)| label.to_string())
        })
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

    // gasho-web's sidebar tooltip (`tip`).
    #[test]
    fn the_tip_tells_a_folded_row_s_name_or_an_open_named_worktree_s_branch_and_stays_until_the_list_is_left() {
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
        over(cx, unnamed.center());
        assert_eq!(tip(&root, cx), None, "open, a row tells nothing besides");
        over(cx, named.center());
        assert_eq!(tip(&root, cx).as_deref(), Some("ブランチ s3"));
        cx.run_until_parked();
        let face = cx.debug_bounds("tooltip").expect("it is drawn");
        assert!(
            face.left() >= named.right() + px(6.) && face.left() <= named.right() + px(10.),
            "{face:?}"
        );
        assert_eq!(face.center().y, named.center().y);

        // Between the rows, it stays; out of the list, it goes.
        over(cx, named.bottom_left() + point(px(20.), px(1.)));
        assert_eq!(tip(&root, cx).as_deref(), Some("ブランチ s3"));
        over(cx, point(px(900.), px(450.)));
        assert_eq!(tip(&root, cx), None);
        assert!(
            root.read_with(cx, |root, _| root.sidebar.tip.leaving.is_some()),
            "it fades out"
        );

        // Folding, it goes, though the pointer stays on its row; folded, each row tells its name and its line.
        let first = laid(&root, cx, row("m1", "/r1"));
        let pointer = first.origin + point(px(20.), px(10.));
        over(cx, pointer);
        assert_eq!(tip(&root, cx).as_deref(), Some("ブランチ s1"));
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        assert!(laid(&root, cx, row("m1", "/r1")).contains(&pointer), "still on its row");
        assert_eq!(tip(&root, cx), None);
        over(cx, point(px(900.), px(450.)));
        let folded = laid(&root, cx, row("m1", "/r2"));
        over(cx, folded.center());
        assert_eq!(tip(&root, cx).as_deref(), Some("tools-name · Tools · box"));
    }

    // As gasho-web's `:hover`, a key leaves the row under the pointer lit, with its tip, and the list holding it;
    // gpui's `hover` and `on_hover` let them go from a key's press until the pointer moved.
    #[test]
    fn the_row_under_the_pointer_keeps_its_light_its_tip_and_the_list_s_hold_as_keys_are_pressed() {
        use super::super::anim::hover_seen;
        use gpui::Modifiers;

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = heading_window(&mut app, Grouping::Flat);
        let row = format!("worktree-{}", worktree::key("m1", "/r2"));
        let at = laid(&root, cx, row.clone());
        cx.simulate_mouse_move(at.center(), None, Modifiers::none());
        let seen = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| {
            laid(root, cx, row.clone());
            let lit = hover_seen::get(&row).expect("the row is laid out").0;
            (lit, tip(root, cx), root.read_with(cx, |root, _| root.sidebar.over_list))
        };
        let before = seen(&root, cx);
        assert_eq!(before, (true, Some("ブランチ s3".into()), true), "under the pointer");
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert_eq!(seen(&root, cx), before, "a key leaves them");

        // As keys are pressed, the rows move under the pointer: the one that comes there tells its own, as Chromium
        // hovers what comes under a pointer that stays.
        let unnamed = laid(&root, cx, format!("worktree-{}", worktree::key("m2", "/r1")));
        let pointer = unnamed.origin + point(px(20.), px(4.));
        cx.simulate_mouse_move(pointer, None, Modifiers::none());
        cx.simulate_keystrokes("a");
        assert_eq!(tip(&root, cx), None, "an unnamed row tells nothing besides");
        root.update(cx, |root, _| root.sidebar.grouping = Grouping::Repo);
        assert!(
            laid(&root, cx, row.clone()).contains(&pointer),
            "the named row came under it"
        );
        assert_eq!(tip(&root, cx).as_deref(), Some("ブランチ s3"));

        // Folded, the アカウント button tells its name; a key leaves it.
        root.update(cx, |root, cx| root.toggle_sidebar(cx));
        cx.simulate_mouse_move(point(px(900.), px(450.)), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_secs(1));
        laid(&root, cx, row.clone());
        let accounts = root
            .read_with(cx, |root, _| root.sidebar.tip.accounts.get())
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
        cx.simulate_mouse_move(icon.center(), None, Modifiers::none());
        assert_eq!(tip(&root, cx).as_deref(), Some("gasho · box · 確認 1"));
        cx.simulate_mouse_down(icon.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(icon.center(), MouseButton::Left, Modifiers::none());
        root.read_with(cx, |root, _| {
            assert!(!root.sidebar.collapsed, "the sidebar opens");
            let folded = root.sidebar.folded_groups.get(&Grouping::Repo);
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
        cx.simulate_mouse_move(row.center(), None, Modifiers::none());
        assert_eq!(tip(&root, cx), None, "the row is out of the pointer's reach");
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
        let open = root.read_with(cx, |root, _| {
            matches!(&root.screen, Screen::Connected(live)
                if matches!(live.dialog, Some(super::super::dialogs::Dialog::RepoUnregister(_))))
        });
        assert!(open, "m1 has /r1 registered");
        let folder = cx.debug_bounds("fact-フォルダー").expect("its folder");
        let server = cx.debug_bounds("fact-working server").expect("its working server");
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
            root.sidebar.grouping = Grouping::Flat;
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
        let together = root.read_with(cx, |root, _| root.sidebar.together);
        assert_eq!(together, view == "sidebar-list");
        let row = |cx: &mut VisualTestContext, i: usize| {
            let selector = format!("sortable-{}", worktree::key("m1", &format!("/w{i:02}"))).leak();
            cx.debug_bounds(selector).expect("the row is drawn")
        };
        let view = cx.debug_bounds(view).expect("what scrolls");
        assert!(row(cx, 19).bottom() > view.bottom(), "the last is out of view at first");
        let last_id = SharedString::from(format!("worktree-{}", worktree::key("m1", "/w19"))).into();
        root.update(cx, |_, cx| cx.notify());
        assert!(root.read_with(cx, |root, _| root.sidebar.motion.laid(&last_id).is_none()));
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
        assert!(root.read_with(cx, |root, _| root.sidebar.motion.laid(&last_id).is_some()));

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
        // The menu's border and padding.
        let inside_menu = |cx: &mut gpui::VisualTestContext| {
            let menu = cx.debug_bounds("repo-filter-menu").unwrap();
            menu.size.width - px(2. + 12.) - cx.debug_bounds("repo-manage").unwrap().size.width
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
        let manage = cx.debug_bounds("repo-manage").unwrap();
        assert!(manage.bottom() <= menu.bottom(), "the parts under it show whole");

        // Lower than its parts that do not shrink: the menu scrolls, and gives up its bar's room.
        cx.simulate_resize(size(px(1400.), px(240.)));
        settled(cx);
        let menu = cx.debug_bounds("repo-filter-menu").unwrap();
        assert_eq!(menu.size.height, px(240. - 16.));
        assert_eq!(inside_menu(cx), px(6.));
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

    // gasho-web's `scrolled`: once the list is scrolled more than 2px under the part of the sidebar that stays, that part
    // casts a 1px line of white at 7% and a shadow `0 8px 16px -12px` of black at 25% on it, over `transition-shadow`.
    #[test]
    fn the_part_that_stays_casts_a_line_and_a_shadow_on_the_list_scrolled_under_it() {
        use gpui::{VisualTestContext, size};

        let mut app = gpui::TestAppContext::single();
        let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| saving_root(&paired(), cx).0);
        // Low enough for the list to scroll, with room enough for it to scroll alone.
        cx.simulate_resize(size(px(1400.), px(518.)));
        cx.run_until_parked();
        let overflows = root.read_with(cx, |root, _| root.sidebar.list_scroll.max_offset().y);
        assert!(overflows > px(3.), "{overflows:?}");
        let scrolled = |y: f32, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                root.sidebar.list_scroll.set_offset(point(px(0.), px(-y)));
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
        let shadow = |color, y, blur, spread| BoxShadow {
            color,
            offset: point(px(0.), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        assert_eq!(
            SCROLLED_SHADOWS.with_borrow(Clone::clone),
            [
                // gpui's blur is CSS's σ: half its 16.
                shadow(alpha(0x000000, 0x40).into(), 8., 8., -12.),
                // The line, which CSS lists first, drawn over the shadow.
                shadow(alpha(0xffffff, 0x12).into(), 1., 0., 0.),
            ]
        );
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
        let mut seen = HashSet::new();
        for height in 488..=508 {
            cx.simulate_resize(size(px(1400.), px(height as f32)));
            drawn(cx);
            let room = bounds("sidebar-list", cx).size.height - bounds("sidebar-fixed", cx).size.height;
            let together = root.read_with(cx, |root, _| root.sidebar.together);
            assert_eq!(together, room < px(144.), "{height}: {room:?}");
            seen.insert(together);
        }
        assert_eq!(seen.len(), 2, "both sides of LIST_MIN");

        let scrolled = |height: f32, cx: &mut VisualTestContext| {
            cx.simulate_resize(size(px(1400.), px(height)));
            drawn(cx);
            root.update(cx, |root, cx| {
                let down = root.sidebar.list_scroll.max_offset().y;
                assert!(down > px(3.), "{height}: {down:?}");
                root.sidebar.list_scroll.set_offset(point(px(0.), -down));
                cx.notify();
            });
            drawn(cx);
            let together = root.read_with(cx, |root, _| root.sidebar.together);
            let moved = bounds("sidebar-list", cx).top() - bounds("sidebar-fixed", cx).top();
            (together, moved, cx.debug_bounds("sidebar-scrolled"))
        };
        let (together, moved, shadow) = scrolled(360., cx);
        assert!(together);
        assert!(
            moved > px(0.),
            "the part that stays scrolled up with the list: {moved:?}"
        );
        assert_eq!(shadow, None);
        let (together, moved, shadow) = scrolled(518., cx);
        assert!(!together);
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
    fn folding_moves_the_width_by_the_spring_and_dragging_the_edge_moves_it_at_once() {
        gpui_platform::headless().run(|cx| {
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
                root.press_edge(Pane::Sidebar, WIDTH, 1, cx);
                root.drag_edges(&drag(300.), cx);
                frame(root, ms(2000));
                assert_eq!(root.sidebar.motion.width(), 300.);
                assert!(!root.sidebar.motion.moving());
                root.release_edges(cx);
                frame(root, ms(2016));
                assert!(!root.sidebar.motion.moving());
                // Pressed twice, it springs back to its own width.
                root.press_edge(Pane::Sidebar, 300., 2, cx);
                frame(root, ms(2032));
                frame(root, ms(2132));
                let width = root.sidebar.motion.width();
                assert!(WIDTH < width && width < 300., "{width}");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_drawer_closed_by_esc_slides_out_before_it_is_gone() {
        gpui_platform::headless().run(|cx| {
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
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
                assert_eq!(order(root), ["/c", "/a", "/b"]);
                let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);
                let first = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen")
                    };
                    root.sidebar_entries(live, &root.narrowed(live))[0].path.clone()
                };
                root.pick_grouping(Grouping::Repo, cx);
                assert_eq!(first(root), "/a");
                root.pick_grouping(Grouping::Flat, cx);
                assert_eq!(first(root), "/c");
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
                assert_eq!(root.shown_grouping(live), Grouping::Flat);
                with_headings(root);
                assert_eq!(
                    shown_groups(root),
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
                assert_eq!(root.sidebar.move_error.as_ref().map(|(text, _)| text), None);
                assert_eq!(
                    shown_groups(root),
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
                root.restore_sidebar(kept.clone());
                with_headings(root);
                assert_eq!(shown_groups(root)[2].1, ["/c", "/b"]);
                // From a file written before, which kept it apart.
                let older: config::Sidebar = serde_json::from_value(serde_json::json!({
                    "grouping": "manual",
                    "headingOrder": {(grouping::OTHER): [c, b]},
                }))
                .unwrap();
                root.restore_sidebar(older);
                with_headings(root);
                assert_eq!(shown_groups(root)[2].1, ["/c", "/b"]);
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
            let mut root = saving_root(&paired(), cx).0;
            root.sidebar.grouping = Grouping::Flat;
            root
        });
        cx.simulate_resize(size(px(1400.), px(398.)));
        cx.run_until_parked();
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert!(root.read_with(cx, |root, _| root.sidebar.together));
        let list = cx.debug_bounds("sidebar-list").expect("the sidebar");
        let row = cx.debug_bounds("sortable-m1\u{1f}/a").expect("the row is drawn");
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(row.center(), MouseButton::Left, none);
        let end = point(row.center().x, list.bottom() - px(2.));
        cx.simulate_mouse_move(end, held, none);
        cx.simulate_mouse_move(end, held, none);
        assert!(root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        for _ in 0..10 {
            cx.executor().advance_clock(Duration::from_millis(16));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let down = root.read_with(cx, |root, _| root.sidebar.list_scroll.offset().y);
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
            let mut root = saving_root(&paired(), cx).0;
            root.sidebar.grouping = Grouping::Flat;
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
        assert!(!root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        // Over /a: it follows the pointer, no higher than the first row, and takes /a's place at once.
        let to = a.center() - point(px(0.), px(10.));
        cx.simulate_mouse_move(to, held, none);
        cx.simulate_mouse_move(to, held, none);
        assert!(root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        assert_eq!(row(cx, "/c").top(), a.top());
        assert_eq!(row(cx, "/c").left(), c.left());
        assert_eq!(root.read_with(cx, |root, _| order(root)), ["/a", "/b", "/c"]);
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        let path = root.read_with(cx, |root, _| root.path.clone().unwrap());
        assert_eq!(root.read_with(cx, |root, _| order(root)), ["/c", "/a", "/b"]);
        let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
        assert_eq!(saved(&path).order, keys);
        // The button let go on it does not open it.
        assert_eq!(route(cx), opened);

        // Esc while dragged: back where it was, and nothing written.
        let (a, b) = (row(cx, "/a"), row(cx, "/b"));
        cx.simulate_mouse_down(b.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(a.center() + point(px(0.), px(10.)), held, none);
        cx.simulate_mouse_move(a.center(), held, none);
        assert!(root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        cx.simulate_keystrokes("escape");
        assert!(!root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        cx.simulate_mouse_up(a.center(), MouseButton::Left, none);
        assert_eq!(root.read_with(cx, |root, _| order(root)), ["/c", "/a", "/b"]);
        assert_eq!(saved(&path).order, keys);

        // The window going to the back: let go where it is, as gasho-web's `onBlur`. Once /b has slid back where it
        // was: until then it is drawn over the others, and may be over /c.
        let b = worktree::key("m1", "/b");
        for _ in 0..200 {
            if !root.read_with(cx, |root, _| root.sidebar.sort.raised(&SortList::Worktrees, &b)) {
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
        assert!(!root.read_with(cx, |root, _| root.sidebar.sort.dragging()));
        let keys: Vec<String> = ["/a", "/c", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
        assert_eq!(saved(&path).order, keys);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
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
                root.sidebar.selection = HashSet::from([b.clone(), c.clone()]);
                root.hold_list(true);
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
                assert_eq!(shown_groups(root), groups_of(&[("h1", &["/a"]), ("h2", &["/b", "/c"])]));
                root.hold_list(false);
                assert_eq!(shown_groups(root), groups_of(&[("h1", &["/a"]), ("h2", &["/b", "/c"])]));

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
                root.sidebar.over_list = true;
                root.hold_list(true);
                // /c is used and waits: its row stays where it was meanwhile.
                used(root, 2, 400., SessionStatus::Waiting);
                assert_eq!(order(root), ["/a", "/b", "/c"]);
                root.hold_list(false);
                assert_eq!(order(root), ["/c", "/a", "/b"]);

                // Grouped by status: /b, waiting now, stays among those idle meanwhile, in its place. Every category
                // shows, an empty one too, as gasho-web's.
                root.pick_grouping(Grouping::Status, cx);
                root.hold_list(true);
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
                assert_eq!(shown_groups(root), status(&["/c"], &["/a", "/b"]));
                root.hold_list(false);
                assert_eq!(shown_groups(root), status(&["/b", "/c"], &["/a"]));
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
                assert!(!root.has_order(Grouping::Flat));
                root.reorder(SortList::Worktrees, moving_ids(&[&c, &b, &a]), cx);
                assert!(root.has_order(Grouping::Flat));

                root.pick_grouping(Grouping::Repo, cx);
                assert!(!root.has_order(Grouping::Repo));
                let ids = |root: &Root| shown_groups(root).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
                let last_used = ids(root);
                let (ra, rb) = (last_used[0].clone(), last_used[1].clone());
                assert_eq!(shown_groups(root)[1].1, ["/b", "/c"]);
                root.reorder(SortList::Groups, vec![rb.clone(), ra.clone()], cx);
                root.reorder(SortList::Rows(rb.clone()), moving_ids(&[&c, &b]), cx);
                assert_eq!(
                    shown_groups(root),
                    [
                        (rb.clone(), vec!["/c".to_owned(), "/b".to_owned()]),
                        (ra.clone(), vec!["/a".to_owned()])
                    ]
                );
                root.toggle_fold_group(&ra, cx);
                assert!(root.has_order(Grouping::Repo));
                // Opened again: the same order.
                root.restore_sidebar(saved(&path));
                assert_eq!(ids(root), [rb.clone(), ra.clone()]);
                assert_eq!(shown_groups(root)[0].1, ["/c", "/b"]);

                root.reset_order(cx);
                assert!(!root.has_order(Grouping::Repo));
                assert_eq!(ids(root), last_used);
                let kept = saved(&path);
                assert!(kept.group_order.is_empty() && kept.row_order.is_empty());
                assert!(kept.folded_groups[&Grouping::Repo].contains(&ra));
                // The ungrouped order stays the ungrouped list's own.
                assert!(root.has_order(Grouping::Flat));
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
                again.restore_sidebar(saved(&path));
                again.ws_event(snapshot(serde_json::json!([])), cx);
                assert_eq!(listed(&again), ["/wt", "/loose"]);

                root.open_worktree_remove(&worktree::key("m1", "/wt"), cx);
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                let Some(Dialog::WorktreeRemove(d)) = &mut live.dialog else {
                    panic!("the dialog to remove it opens");
                };
                d.busy = Some("r1".into());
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
                root.reorder(
                    SortList::Moving,
                    moving(&[("h1", &[]), ("h2", &[&b]), (grouping::OTHER, &[&a, &c])]),
                    cx,
                );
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
                assert!(!root.sidebar.reactions_folded);
                root.toggle_fold_reactions(cx);
                assert!(saved(&path).reactions_folded);
                assert_eq!(written(&path)["reactionsFolded"], true);

                root.restore_sidebar(saved(&path));
                assert!(root.sidebar.reactions_folded, "folded when the app opens again");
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

                root.restore_sidebar(kept);
                assert_eq!(root.sidebar.grouping, Grouping::Status);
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
    fn selected(root: &Root) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        root.selected_worktrees(live)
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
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
                assert_eq!(shown(root), [("m1".to_owned(), "/r2".to_owned())]);

                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let rows: Vec<_> = root
                    .palette_entries(live, &root.lists(live))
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
                let unavailable = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let entries = root.palette_entries(live, &root.lists(live));
                    [super::super::Command::Previous, super::super::Command::Next].map(|command| {
                        entries
                            .iter()
                            .find(|e| e.command == command)
                            .and_then(|e| e.unavailable.clone())
                    })
                };
                // On /b, between /a and /c.
                assert_eq!(unavailable(root), [None, None]);
                root.open_worktree(&worktree::key("m1", "/a"), cx);
                assert_eq!(
                    unavailable(root),
                    [Some("サイドバーの一番上の worktree です。".to_owned()), None]
                );
                root.open_worktree(&worktree::key("m1", "/c"), cx);
                assert_eq!(
                    unavailable(root),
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
                let label = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    root.palette_entries(live, &root.lists(live))
                        .into_iter()
                        .find(|entry| matches!(entry.command, super::super::Command::Sidebar))
                        .unwrap()
                        .item
                        .label
                };

                root.sidebar.fit(768.);
                assert_eq!(label(root), "サイドバーを畳む");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.collapsed);

                root.sidebar.fit(767.);
                assert_eq!(label(root), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert_eq!(label(root), "サイドバーを開く");
                root.run_sidebar_command(cx);
                assert!(root.sidebar.drawer);
                assert!(root.sidebar.collapsed);

                root.sidebar.fit(768.);
                assert_eq!(label(root), "サイドバーを開く");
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
                assert_eq!(route(root), Route::Settings);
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
                assert!(error.starts_with("中断できませんでした"), "{error}");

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
        let key = |s: &'static str| Keystroke::parse(s).unwrap();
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
                root.sidebar.focused = Some((SortList::Worktrees, c.clone()));
                assert_eq!(order(root), ["/a", "/b", "/c"]);
                assert!(root.step_sorted(-1, cx));
                assert_eq!(order(root), ["/a", "/c", "/b"]);
                assert!(root.step_sorted(-1, cx));
                // It stops at the ends.
                assert!(root.step_sorted(-1, cx));
                assert_eq!(order(root), ["/c", "/a", "/b"]);
                let keys: Vec<String> = ["/c", "/a", "/b"].iter().map(|p| worktree::key("m1", p)).collect();
                assert_eq!(saved(&path).order, keys);

                // A heading moves its category.
                root.pick_grouping(Grouping::Repo, cx);
                let ids = |root: &Root| shown_groups(root).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
                let (first, second) = (ids(root)[0].clone(), ids(root)[1].clone());
                root.sidebar.focused = Some((SortList::Groups, first.clone()));
                assert!(root.step_sorted(1, cx));
                assert_eq!(ids(root), [second.clone(), first.clone()]);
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
}
