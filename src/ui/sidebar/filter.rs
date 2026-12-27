// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The menu at the right of the worktrees' title, as gasho-web's `repo-filter.tsx`: it narrows the list to some
//! repositories, groups it, nests it, and, in Gasho, opens the dialog that registers repositories. It opens at the right of its
//! button beside the page, and below it in the drawer, moved up over it as far as it needs to fit; the repositories'
//! rows scroll in a box of about eight rows, which shrinks first on a low window, while the parts under it show whole.
//! Pressing outside it, or its button again, closes it.

use crate::ui::touch::ScrollsDown as _;
use std::collections::HashSet;

use gasho_gpui::i18n;
use gasho_gpui::motion::{CubicBezier, Tween};
use gasho_gpui::worktree::RepoChoice;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    Anchor, AnyElement, Context, Div, ElementId, MouseButton, Rgba, SharedString, Transformation, anchored, deferred,
    div, point, prelude::*, px, size,
};

use super::super::anim::{self, HoverColorsExt, Timing, TransitionExt, mix_oklab};
use super::super::enter;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{KeyedExt, Stop, act};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_600, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, SURFACE,
    SURFACE_RAISED, TwShadow, TwText, border, is_light,
};
use super::super::{Root, tooltip, touch, trial};

/// The room between the menu and its button, and between the menu and the window's edges (gasho-web's `GAP`, `EDGE`).
const GAP: f32 = 4.;
const EDGE: f32 = 8.;
/// The repositories' box: at most about eight rows (`max-h-64`), at least one (`min-h-8`).
const BOX_MAX: f32 = 256.;
const BOX_MIN: f32 = 32.;

/// What the menu shows.
pub(in crate::ui) struct Filter<'a> {
    pub choices: &'a [RepoChoice],
    /// The keys of the repositories the list is narrowed to.
    pub narrowed: &'a HashSet<String>,
    /// There are several working servers: each repository tells its own.
    pub several: bool,
    /// The grouping shown.
    pub grouping: Grouping,
    pub manual_offered: bool,
    pub nested: bool,
    /// In the drawer: the menu opens below its button.
    pub below: bool,
    pub window_height: f32,
    /// The item the keys or the pointer highlight, among [`items`] (Radix's `data-highlighted`).
    pub highlight: Option<usize>,
}

/// What an item of the menu does.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::ui) enum FilterItem {
    /// A repository to narrow the list to too, or no longer; `None`: 「すべて」.
    Repo(Option<String>),
    Grouping(Grouping),
    Nest,
    /// 「リポジトリを登録・解除…」.
    Manage,
}

/// The groupings offered, with the ids of their items and of their names' texts (gasho-web's `worktree-groupings.ts`).
/// An older gasho-hub keeps no headings: 「手で決めた状態」 is not offered.
fn groupings(manual_offered: bool) -> impl Iterator<Item = (Grouping, &'static str, &'static str)> {
    [
        (Grouping::Flat, "group-flat", "sidebar-filter-flat"),
        (Grouping::Repo, "group-repo", "sidebar-filter-by-repo"),
        (Grouping::Status, "group-status", "sidebar-filter-by-status"),
        (Grouping::Manual, "group-manual", "sidebar-filter-by-hand"),
    ]
    .into_iter()
    .filter(move |(grouping, ..)| *grouping != Grouping::Manual || manual_offered)
}

/// The menu's items, in the order they show, which the keys go through.
pub(in crate::ui) fn items(choices: &[RepoChoice], manual_offered: bool) -> Vec<FilterItem> {
    std::iter::once(FilterItem::Repo(None))
        .chain(choices.iter().map(|c| FilterItem::Repo(Some(c.key.clone()))))
        .chain(groupings(manual_offered).map(|(g, ..)| FilterItem::Grouping(g)))
        .chain([FilterItem::Nest])
        .chain(trial::registers_in_filter().then_some(FilterItem::Manage))
        .collect()
}

/// What the menu's button says of itself: what the list is narrowed to and how it is grouped, where it is.
pub(super) fn label(choices: &[RepoChoice], narrowed: &HashSet<String>, grouping: Grouping) -> String {
    let picked: Vec<&str> = choices
        .iter()
        .filter(|c| narrowed.contains(&c.key))
        .map(|c| c.name.as_str())
        .collect();
    let picked = (!picked.is_empty())
        .then(|| i18n::text_with("sidebar-filter-on-repos", [("repos", i18n::listed(picked).into())]));
    let grouped = groupings(true)
        .find(|(g, ..)| *g == grouping && *g != Grouping::Flat)
        .map(|(.., name)| i18n::text_with("sidebar-filter-on-grouping", [("grouping", i18n::text(name).into())]));
    match i18n::listed(picked.into_iter().chain(grouped)) {
        states if states.is_empty() => i18n::text("sidebar-filter-button").into(),
        states => i18n::text_with("sidebar-filter-button-on", [("states", states.into())]),
    }
}

/// The menu's button, `on` while the list is narrowed or grouped, saying `label`, with the menu while `open`.
pub(super) fn button(
    on: bool,
    label: String,
    open: Option<Filter>,
    stop: &Stop,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let below = open.as_ref().is_some_and(|f| f.below);
    div()
        .relative()
        .flex_none()
        .child(
            super::section_button("repo-filter", "list-filter", on, open.is_some())
                .debug_selector(|| "repo-filter".into())
                .when(open.is_none(), |b| b.tooltip(tooltip::text(label)))
                // Pressed with the menu open, the press is not one outside it ([`menu`]): the menu closes as Radix's
                // does, by its button.
                .capture_any_mouse_down(
                    cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.filter_pressed = true)),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.update_sidebar(cx, |sidebar| sidebar.filter_pressed = false);
                        this.toggle_filter(cx);
                    }),
                )
                .keyed(
                    stop,
                    act(cx, |this, _, cx| {
                        this.toggle_filter(cx);
                        // Opened by a key, its first item is highlighted, as Radix's menu.
                        this.sidebar_view.as_mut(cx).filter_highlight = Some(0);
                    }),
                ),
        )
        .when_some(open, |b, filter| {
            let at = div().absolute().size_0();
            let at = if below {
                at.top_full().right_0()
            } else {
                at.top_0().left_full()
            };
            b.child(at.child(menu(filter, cx)))
        })
}

/// The menu, at its button's right, or below it.
fn menu(filter: Filter, cx: &Context<Root>) -> impl IntoElement + use<> {
    let still = anim::motion_reduced(cx);
    let label = |id: &str| {
        div()
            .flex_none()
            .px(px(10.))
            .pt_1()
            .pb(px(6.))
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text(id))
    };
    let section = |label_id: Option<&str>| {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(div().my_1().h(px(1.)).bg(border()))
            .children(label_id.map(label))
    };
    let all_items = items(filter.choices, filter.manual_offered);
    let highlight = filter.highlight;
    let item = |id: SharedString, mark: AnyElement, text: AnyElement, what: FilterItem| {
        let selector = id.to_string();
        let at = all_items.iter().position(|i| *i == what);
        div()
            .id(id)
            .debug_selector(move || selector)
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(RADIUS_LG))
            .when(at.is_some() && at == highlight, |b| b.bg(HIGHLIGHT()))
            .hover_now(|b| b.bg(HIGHLIGHT()))
            // The pointer over it highlights it, from where the keys go on (Radix's `onPointerMove`).
            .on_mouse_move(cx.listener(move |this, _, _, cx| {
                if at.is_some() && this.sidebar_view.read(cx).filter_highlight != at {
                    this.sidebar_view.as_mut(cx).filter_highlight = at;
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.run_filter_item(what.clone(), window, cx)))
            .child(mark)
            .child(div().flex_1().min_w_0().truncate().child(text))
    };
    let all = filter.narrowed.is_empty();
    let repos = (!filter.choices.is_empty()).then(|| {
        div()
            .id("repo-filter-repos")
            .debug_selector(|| "repo-filter-repos".into())
            .flex()
            .flex_col()
            .flex_shrink(1.)
            .min_h(px(BOX_MIN))
            .max_h(px(BOX_MAX))
            .scroll_down()
            .children(filter.choices.iter().map(|choice| {
                let checked = filter.narrowed.contains(&choice.key);
                let name = div()
                    .child(choice.name.clone())
                    .when(filter.several, |b| {
                        let selector = format!("repo-machine-{}", choice.key);
                        b.child(
                            div()
                                .debug_selector(move || selector)
                                .tw_text_xs()
                                .text_color(MUTED_ON_GRAY())
                                .child(i18n::in_a_row(["", &choice.machine_name])),
                        )
                    })
                    .flex()
                    .items_baseline();
                item(
                    format!("repo-{}", choice.key).into(),
                    checkbox(SharedString::from(format!("repo-check-{}", choice.key)), checked, still)
                        .into_any_element(),
                    name.into_any_element(),
                    FilterItem::Repo(Some(choice.key.clone())),
                )
            }))
            .scrollbars()
    });
    let groupings = groupings(filter.manual_offered).map(|(grouping, id, text)| {
        item(
            id.into(),
            radio(SharedString::from(format!("{id}-mark")), filter.grouping == grouping).into_any_element(),
            i18n::text(text).into_any_element(),
            FilterItem::Grouping(grouping),
        )
    });
    let body = div()
        .id("repo-filter-menu")
        .debug_selector(|| "repo-filter-menu".into())
        .occlude()
        .max_h(px((filter.window_height - 2. * EDGE).max(BOX_MIN)))
        .flex()
        .flex_col()
        .scroll_down()
        .p(px(6.))
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            if !this.update_sidebar(cx, |sidebar| std::mem::take(&mut sidebar.filter_pressed)) {
                this.close_filter(cx);
            }
        }))
        // The pointer leaving the items leaves none highlighted (Radix's `onPointerLeave`).
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if !*hovered
                && this
                    .update_sidebar(cx, |sidebar| sidebar.filter_highlight.take())
                    .is_some()
            {
                this.sidebar_shows(cx);
            }
        }))
        .child(label("sidebar-filter-repos"))
        .child(item(
            "repo-all".into(),
            checkbox("repo-check-all", all, still).into_any_element(),
            i18n::text("common-all").into_any_element(),
            FilterItem::Repo(None),
        ))
        .children(repos)
        .child(section(Some("sidebar-filter-grouping")).children(groupings))
        .child(section(Some("sidebar-filter-view")).child(item(
            "nest".into(),
            checkbox("nest-check", filter.nested, still).into_any_element(),
            i18n::text("sidebar-filter-nest").into_any_element(),
            FilterItem::Nest,
        )))
        .when(trial::registers_in_filter(), |b| {
            b.child(section(None).child(item(
                "repo-manage".into(),
                icon("folder-git-2", 16., MUTED_FG()).into_any_element(),
                i18n::text("sidebar-filter-manage").into_any_element(),
                FilterItem::Manage,
            )))
        })
        .scrollbars();
    let (corner, offset) = if filter.below {
        (Anchor::TopRight, point(px(0.), px(GAP)))
    } else {
        (Anchor::TopLeft, point(px(GAP), px(0.)))
    };
    deferred(
        anchored()
            .anchor(corner)
            .offset(offset)
            .snap_to_window_with_margin(px(EDGE))
            .child(touch::fit(
                enter::panel(
                    "repo-filter-enter",
                    div().min_w(px(208.)).max_w(px(288.)).flex().flex_col(),
                    div()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE())
                        .shadow(TwShadow::Xl.layers()),
                    body,
                ),
                EDGE,
            )),
    )
    .with_priority(1)
}

impl Root {
    /// Does what an item of the filter's menu does.
    pub(in crate::ui) fn run_filter_item(
        &mut self,
        item: FilterItem,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        match item {
            FilterItem::Repo(repo) => self.pick_repo(repo.as_deref(), cx),
            FilterItem::Grouping(grouping) => self.pick_grouping(grouping, cx),
            FilterItem::Nest => self.toggle_nesting(cx),
            FilterItem::Manage => {
                self.close_filter(cx);
                self.open_repos(window, cx);
            }
        }
    }

    /// The keys of the filter's menu (Radix's `DropdownMenu`): ↑↓, Home and End move the highlight, Enter and Space
    /// do what the item highlighted does. Whether it took the key.
    pub(in crate::ui) fn filter_key(&mut self, key: &str, window: &mut gpui::Window, cx: &mut Context<Self>) -> bool {
        let super::super::Screen::Connected(live) = &self.screen else {
            return false;
        };
        let choices = gasho_gpui::worktree::repo_choices(live.machines.list.worktrees());
        let all = items(&choices, super::super::headings(live).is_some());
        match key {
            "up" | "down" | "home" | "end" => {
                let usable = vec![true; all.len()];
                let mut sidebar = self.sidebar_view.as_mut(cx);
                sidebar.filter_highlight = super::super::dialogs::menu_step(&usable, sidebar.filter_highlight, key);
                true
            }
            "enter" | "space" => {
                if let Some(item) = self
                    .sidebar_view
                    .read(cx)
                    .filter_highlight
                    .and_then(|i| all.get(i).cloned())
                {
                    self.run_filter_item(item, window, cx);
                }
                true
            }
            _ => false,
        }
    }
}

/// framer-motion's ease of gasho-web's `DrawCheckbox`, for each part of its keyframes.
const POP: CubicBezier = CubicBezier::new(0.16, 1., 0.3, 1.);
/// framer-motion's tween when none is given (`[0.25, 0.1, 0.35, 1]`), and the check's own.
const FADE: CubicBezier = CubicBezier::new(0.25, 0.1, 0.35, 1.);
const DRAW: CubicBezier = CubicBezier::new(0.65, 0., 0.35, 1.);
/// The time the checkbox moves for once checked: that of its longest part, the check's scale.
const CHECKING_MS: f32 = 360.;
/// The room around the check for it to grow into as it overshoots (to 1.18 of its 12).
const OVER: f32 = 2.;

/// The value at `t` (0 to 1) of framer-motion's keyframes `frames`, evenly spaced, each part eased by `ease`.
fn keyframes(frames: [f32; 3], ease: CubicBezier, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let (from, to, along) = if t < 0.5 {
        (frames[0], frames[1], t * 2.)
    } else {
        (frames[1], frames[2], (t - 0.5) * 2.)
    };
    from + (to - from) * ease.at(along)
}

/// How far the check `M3.5 8.5 L6.5 11.5 L12.5 5` (in a box of 16) reaches across, once drawn `drawn` (0 to 1) of its
/// length: its x grows all along it, so that what is drawn of it is what lies left of there.
fn drawn_to(drawn: f32) -> f32 {
    const FIRST: f32 = 4.242_641;
    const LENGTH: f32 = FIRST + 8.845_903;
    let along = drawn.clamp(0., 1.) * LENGTH;
    if along <= FIRST {
        3.5 + 3. * along / FIRST
    } else {
        6.5 + 6. * (along - FIRST) / (LENGTH - FIRST)
    }
}

/// What the checkbox draws `ms` after it was checked: the box's scale, the check's scale and opacity, and how far the
/// check reaches across its box of 16, with its round end.
fn checking(ms: f32) -> (f32, f32, f32, f32) {
    let box_scale = keyframes([0.9, 1.04, 1.], POP, ms / 320.);
    let check_scale = keyframes([0.6, 1.18, 1.], POP, ms / 360.);
    let opacity = FADE.at((ms / 120.).min(1.));
    let drawn = DRAW.at((ms / 280.).min(1.));
    let reach = if drawn >= 1. { 16. } else { drawn_to(drawn) + 1.2 };
    (box_scale, check_scale, opacity, reach)
}

/// gasho-web's `DrawCheckbox`: a box, filled with the primary color and its check once checked. Checked, the box
/// settles with a small overshoot and the check draws itself; not when it is drawn checked at first (a menu opened
/// with it checked), nor with less motion. Unchecked, the check goes at once.
fn checkbox(id: impl Into<ElementId>, checked: bool, still: bool) -> impl IntoElement {
    let on = if checked { 1. } else { 0. };
    let timing: [Timing; 2] = [
        Tween::new(CHECKING_MS as u64, CubicBezier::new(0., 0., 1., 1.)).into(),
        Tween::TRANSITION.into(),
    ];
    div().relative().flex_none().size(px(16.)).with_transitions(
        id,
        [on, on],
        timing,
        move |slot: Div, [along, color]| {
            let (box_scale, check_scale, opacity, reach) = if checked && !still {
                checking(along * CHECKING_MS)
            } else {
                (1., 1., 1., 16.)
            };
            let side = 16. * box_scale;
            let inset = (16. - side) / 2.;
            let face = div()
                .absolute()
                .left(px(inset))
                .top(px(inset))
                .size(px(side))
                .rounded(px(4. * box_scale))
                .border_1()
                .border_color(mix_oklab(mark_edge().into(), PRIMARY().into(), color))
                .bg(mix_oklab(SURFACE_RAISED().into(), PRIMARY().into(), color))
                .flex()
                .items_center()
                .justify_center()
                .when(checked, |face| {
                    // The check, 12 of the box's 16, in its middle, scaled with the box: shown as far across as it
                    // is drawn, with room for it to grow past its 12 as it overshoots.
                    let scale = box_scale * check_scale;
                    let shown = if reach >= 16. {
                        16.
                    } else {
                        (6. + (reach * 0.75 - 6.) * scale + OVER).max(0.)
                    };
                    face.child(
                        div().relative().flex_none().size(px(12.)).child(
                            div()
                                .absolute()
                                .left(px(-OVER))
                                .top(px(-OVER))
                                .w(px(shown))
                                .h(px(12. + 2. * OVER))
                                .overflow_hidden()
                                .opacity(opacity)
                                .child(
                                    icon("draw-check", 12., PRIMARY_FG())
                                        .absolute()
                                        .left(px(OVER))
                                        .top(px(OVER))
                                        .with_transformation(Transformation::scale(size(scale, scale))),
                                ),
                        ),
                    )
                });
            slot.child(face)
        },
    )
}

/// The edge of a box or a circle not picked (`border-border`); in Light, whose border is nearly as pale as the mark and
/// the menu, a deeper gray.
fn mark_edge() -> Rgba {
    if is_light() { NEUTRAL_600() } else { border() }
}

/// gasho-web's `RadioMark`: round, and filled with a dot for the grouping in use.
fn radio(id: impl Into<ElementId>, checked: bool) -> impl IntoElement {
    let on = if checked { 1. } else { 0. };
    div()
        .flex_none()
        .size(px(16.))
        .rounded_full()
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |b| b.child(div().size(px(6.)).rounded_full().bg(PRIMARY_FG())))
        .with_transition(id, on, Tween::TRANSITION, |mark, color| {
            mark.border_color(mix_oklab(mark_edge().into(), PRIMARY().into(), color))
                .bg(mix_oklab(SURFACE_RAISED().into(), PRIMARY().into(), color))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    // The keys go through the items in the order they show: 「すべて」, the repositories, the groupings, then 「入れ子」 and,
    // in Gasho, 「登録・解除…」; 「手で決めた状態」 only where a gasho-hub keeps headings.
    #[test]
    fn the_keys_go_through_the_filter_s_items_in_the_order_they_show() {
        let choices = [RepoChoice {
            key: "m\u{0}/r".into(),
            name: "r".into(),
            machine_name: "m".into(),
        }];
        let mut shown = vec![
            FilterItem::Repo(None),
            FilterItem::Repo(Some("m\u{0}/r".into())),
            FilterItem::Grouping(Grouping::Flat),
            FilterItem::Grouping(Grouping::Repo),
            FilterItem::Grouping(Grouping::Status),
            FilterItem::Grouping(Grouping::Manual),
            FilterItem::Nest,
        ];
        if cfg!(not(feature = "canary")) {
            shown.push(FilterItem::Manage);
        }
        assert_eq!(items(&choices, true), shown);
        assert!(!items(&choices, false).contains(&FilterItem::Grouping(Grouping::Manual)));
    }

    #[test]
    fn the_check_is_drawn_from_its_left_end_to_its_right_one() {
        assert_eq!(drawn_to(0.), 3.5);
        assert!((drawn_to(4.242_641 / 13.088_544) - 6.5).abs() < 1e-4, "at its corner");
        assert!((drawn_to(1.) - 12.5).abs() < 1e-4);
    }

    // gasho-web's `DrawCheckbox`: the box from 0.9 over 1.04 to 1 in 320ms, the check from 0.6 over 1.18 to 1 in
    // 360ms, in from transparent in 120ms, drawn in 280ms.
    #[test]
    fn a_box_checked_settles_with_a_small_overshoot_as_its_check_draws_itself() {
        let (box_scale, check_scale, opacity, _) = checking(0.);
        assert_eq!((box_scale, check_scale, opacity), (0.9, 0.6, 0.));
        let (box_scale, ..) = checking(160.);
        assert!((box_scale - 1.04).abs() < 1e-4);
        let (_, check_scale, ..) = checking(180.);
        assert!((check_scale - 1.18).abs() < 1e-4);
        let (.., opacity, reach) = checking(120.);
        assert_eq!(opacity, 1.);
        assert!(reach < 12.5, "not drawn whole yet");
        assert_eq!(checking(360.), (1., 1., 1., 16.));
    }
}
