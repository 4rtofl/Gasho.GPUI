//! The menu at the right of the worktrees' title, as gasho-web's `repo-filter.tsx`: it narrows the list to some
//! repositories, groups it, nests it, and opens the dialog that registers repositories. It opens at the right of its
//! button beside the page, and below it in the drawer, moved up over it as far as it needs to fit; the repositories'
//! rows scroll in a box of about eight rows, which shrinks first on a low window, while the parts under it show whole.
//! Pressing outside it, or its button again, closes it.

use std::collections::HashSet;

use gasho_gpui::motion::{CubicBezier, Tween};
use gasho_gpui::worktree::RepoChoice;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    Anchor, AnyElement, Context, Div, ElementId, MouseButton, SharedString, Transformation, anchored, deferred, div,
    point, prelude::*, px, rgb, size,
};

use super::super::Root;
use super::super::anim::{self, HoverColorsExt, Timing, TransitionExt, mix_oklab};
use super::super::enter;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{
    FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_RAISED, TwShadow, TwText, border,
};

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
}

/// The menu's button, `on` while the list is narrowed or grouped, with the menu while `open`.
pub(super) fn button(on: bool, open: Option<Filter>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let below = open.as_ref().is_some_and(|f| f.below);
    div()
        .relative()
        .flex_none()
        .child(
            super::section_button("repo-filter", "list-filter", on, open.is_some())
                .debug_selector(|| "repo-filter".into())
                // Pressed with the menu open, the press is not one outside it ([`menu`]): the menu closes as Radix's
                // does, by its button.
                .capture_any_mouse_down(cx.listener(|this, _, _, _| this.sidebar.filter_pressed = true))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.sidebar.filter_pressed = false;
                        this.toggle_filter(cx);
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
    let label = |text: &'static str| {
        div()
            .flex_none()
            .px(px(10.))
            .pt_1()
            .pb(px(6.))
            .tw_text_xs()
            .text_color(rgb(MUTED_FG))
            .child(text)
    };
    let section = |label_text: Option<&'static str>| {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(div().my_1().h(px(1.)).bg(border()))
            .children(label_text.map(label))
    };
    let item = |id: SharedString, mark: AnyElement, text: AnyElement| {
        let selector = id.to_string();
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
            .hover_now(|b| b.bg(rgb(SURFACE_RAISED)))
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
            .overflow_y_scroll()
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
                                .text_color(rgb(MUTED_FG))
                                .child(format!(" · {}", choice.machine_name)),
                        )
                    })
                    .flex()
                    .items_baseline();
                let key = choice.key.clone();
                item(
                    format!("repo-{}", choice.key).into(),
                    checkbox(SharedString::from(format!("repo-check-{}", choice.key)), checked, still)
                        .into_any_element(),
                    name.into_any_element(),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.pick_repo(Some(&key), cx)))
            }))
            .scrollbars()
    });
    let groupings = [
        (Grouping::Flat, "group-flat", "分けない"),
        (Grouping::Repo, "group-repo", "リポジトリごと"),
        (Grouping::Status, "group-status", "作業中・待機中"),
        (Grouping::Manual, "group-manual", "手で決めた状態"),
    ]
    .into_iter()
    // An older gasho-hub keeps no headings: 「手で決めた状態」 is not offered.
    .filter(|(grouping, ..)| *grouping != Grouping::Manual || filter.manual_offered)
    .map(|(grouping, id, text)| {
        item(
            id.into(),
            radio(SharedString::from(format!("{id}-mark")), filter.grouping == grouping).into_any_element(),
            text.into_any_element(),
        )
        .on_click(cx.listener(move |this, _, _, cx| this.pick_grouping(grouping, cx)))
    });
    let body = div()
        .id("repo-filter-menu")
        .debug_selector(|| "repo-filter-menu".into())
        .occlude()
        .max_h(px((filter.window_height - 2. * EDGE).max(BOX_MIN)))
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .p(px(6.))
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .tw_text_sm()
        .text_color(rgb(FOREGROUND))
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            if !std::mem::take(&mut this.sidebar.filter_pressed) {
                this.close_filter(cx);
            }
        }))
        .child(label("リポジトリで絞り込む"))
        .child(
            item(
                "repo-all".into(),
                checkbox("repo-check-all", all, still).into_any_element(),
                "すべて".into_any_element(),
            )
            .on_click(cx.listener(|this, _, _, cx| this.pick_repo(None, cx))),
        )
        .children(repos)
        .child(section(Some("分け方")).children(groupings))
        .child(
            section(Some("表示")).child(
                item(
                    "nest".into(),
                    checkbox("nest-check", filter.nested, still).into_any_element(),
                    "worktree を入れ子にする".into_any_element(),
                )
                .on_click(cx.listener(|this, _, _, cx| this.toggle_nesting(cx))),
            ),
        )
        .child(
            section(None).child(
                item(
                    "repo-manage".into(),
                    icon("folder-git-2", 16., rgb(MUTED_FG)).into_any_element(),
                    "リポジトリを登録・解除…".into_any_element(),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.close_filter(cx);
                    this.open_repos(window, cx);
                })),
            ),
        )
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
            .child(enter::panel(
                "repo-filter-enter",
                div().min_w(px(208.)).max_w(px(288.)).flex().flex_col(),
                div()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(rgb(SURFACE))
                    .shadow(TwShadow::Xl.layers()),
                body,
            )),
    )
    .with_priority(1)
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
                .border_color(mix_oklab(border().into(), rgb(PRIMARY).into(), color))
                .bg(mix_oklab(rgb(SURFACE_RAISED).into(), rgb(PRIMARY).into(), color))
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
                                    icon("draw-check", 12., rgb(PRIMARY_FG))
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
        .when(checked, |b| {
            b.child(div().size(px(6.)).rounded_full().bg(rgb(PRIMARY_FG)))
        })
        .with_transition(id, on, Tween::TRANSITION, |mark, color| {
            mark.border_color(mix_oklab(border().into(), rgb(PRIMARY).into(), color))
                .bg(mix_oklab(rgb(SURFACE_RAISED).into(), rgb(PRIMARY).into(), color))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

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
