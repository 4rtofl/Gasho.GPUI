// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's Reactions (the Beta feature `reactions`, 4rtofl/Gasho.Epic#823), as gasho-web's
//! `components/reactions-sidebar.tsx` and its copy of EasyUI's AvatarStack draw them: under the items, the heading
//! 「Reactions」 (which opens the conversation opened last) with the ▸／▾ that folds what is under it, and the stack of
//! every working server's Reactions in the order they ran (the latest on the left, on top), five at most; the rest are
//! in the dropdown of "+N", in the same order. Each shows its emoji or its name's initials, dim while it is paused, with a blue dot while it has posts not
//! read on this machine, and its name and when it last ran in its tooltip; under the pointer it rises and grows. Pressed,
//! it opens its conversation. Folded to its icons, the sidebar has a row of its own in their place, with the same dot.

use gasho_gpui::automation::{glyph, month_day_time};
use gasho_gpui::local_time;
use gasho_gpui::motion::{Spring, Tween};
use gasho_gpui::usage::now_ms;
use gpui::{
    Anchor, AnyElement, BoxShadow, Context, FontWeight, MouseButton, SharedString, anchored, deferred, div, hsla,
    point, prelude::*, px,
};

use super::super::anim::{self, HoverColorsExt, Timing, TransitionExt, Turn};
use super::super::enter;
use super::super::reactions::{self, Listed, Reactions, STACK_MAX};
use super::super::theme::{
    FOREGROUND, MUTED_FG, NEUTRAL_100, NEUTRAL_400, NEUTRAL_500, RADIUS_2XL, RADIUS_MD, RADIUS_XL, SECONDARY,
    SIDEBAR_BG, SIDEBAR_BORDER, SKY_400, SUBTLE_FG, SURFACE, SURFACE_RAISED, TwShadow, TwText, alpha, border, rgb,
};
use super::super::{Live, Root, tooltip};
use super::motion::{Motion, Part};
use super::{item_row, row_icon, row_text, slot};

/// An avatar's size (`md`, `h-9 w-9`) and how far the next one goes over it (`-ml-3`).
const AVATAR: f32 = 36.;
const OVERLAP: f32 = 12.;
const STEP: f32 = AVATAR - OVERLAP;
/// How much an avatar grows (`scale: 1.25`) and rises (`y: -6`) under the pointer.
const GROW: f32 = 0.25;
const RISE: f32 = 6.;
/// framer-motion's spring of the avatar under the pointer: `{ type: "spring", stiffness: 400, damping: 25 }`.
const SPRING: Spring = Spring::new(400., 25., 1.);
/// The dropdown of "+N" (`w-64`), 4px under it (`sideOffset={4}`), 8px off the window's edges.
const MENU_WIDTH: f32 = 256.;
const MENU_GAP: f32 = 4.;
const EDGE: f32 = 8.;
/// The group of the ▸／▾ beside 「Reactions」, which lights its chevron up.
const FOLD: &str = "reactions-fold";

/// The heading 「Reactions」 and the stack under it, in the full sidebar, with the ▸／▾ that folds the stack, as a group's
/// heading folds its rows (4rtofl/Gasho.Epic#950). `open`: the Reactions screen is open; `folded`: the stack is folded.
pub(in crate::ui) fn section(
    live: &Live,
    reactions: &Reactions,
    open: bool,
    folded: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let list = reactions::by_last_run(reactions::listed(live));
    let heading = div()
        .debug_selector(|| "reactions-heading".into())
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
                .id("reactions-title")
                .debug_selector(|| "reactions-title".into())
                .flex_1()
                .min_w_0()
                .truncate()
                .tw_text_xs()
                .cursor_pointer()
                .text_color(if open { FOREGROUND() } else { SUBTLE_FG() })
                .hover_now(|b| b.text_color(FOREGROUND()))
                .on_click(cx.listener(|this, _, _, cx| this.open_reactions(cx)))
                .child("Reactions"),
        )
        .child(fold_button(folded, cx));
    let body = if folded {
        None
    } else if list.is_empty() {
        let none = div()
            .debug_selector(|| "reactions-none".into())
            .px(px(18.))
            .pb_1()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child("Reaction はまだありません")
            .into_any_element();
        Some(none)
    } else {
        Some(stack(&list, reactions, cx).into_any_element())
    };
    div().flex().flex_col().child(heading).children(body).into_any_element()
}

/// The ▸ beside 「Reactions」, turned to ▾ while their stack shows, lit under the pointer as a group's chevron is.
fn fold_button(folded: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .id("reactions-fold")
        .debug_selector(|| "reactions-fold".into())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(20.))
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .tooltip(tooltip::text(if folded {
            "Reactions を開く"
        } else {
            "Reactions を畳む"
        }))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_fold_reactions(cx)))
        .hover_group(FOLD)
        .hover_now(|b| b.bg(SECONDARY()))
        .child(anim::chevron_lit(
            "reactions-chevron",
            Turn::Quarter,
            !folded,
            14.,
            row_text(),
            FOLD,
            Tween::TRANSITION.lasting(200),
        ))
}

/// The row of the Reactions in the sidebar folded to its icons: the smile, named 「Reactions」 beside it, with the blue
/// dot at its top right while one of them has posts not read.
pub(in crate::ui) fn folded_row(
    live: &Live,
    reactions: &Reactions,
    open: bool,
    motion: &Motion,
    cx: &Context<Root>,
) -> AnyElement {
    let unread = reactions::listed(live).iter().any(|r| reactions.is_unread(r));
    div()
        .flex()
        .flex_col()
        .child(div().mx(px(10.)).my_2().h(px(1.)).bg(SIDEBAR_BORDER()))
        .child(
            item_row("nav-reactions", Part::Fixed, open, Some("Reactions".into()), motion, cx)
                .debug_selector(|| "nav-reactions".into())
                .child(slot(div().relative().child(row_icon("smile", open)).when(
                    unread,
                    |b| {
                        b.child(
                            unread_dot(10.)
                                .debug_selector(|| "nav-reactions-unread".into())
                                .absolute()
                                .top(px(-3.))
                                .right(px(-3.)),
                        )
                    },
                )))
                .on_click(cx.listener(|this, _, _, cx| this.open_reactions(cx))),
        )
        .into_any_element()
}

/// The blue dot of posts not read (`bg-sky-400`), `size` across in a ring of the sidebar's ground (`border-2`).
fn unread_dot(size: f32) -> gpui::Div {
    div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .border_2()
        .border_color(SIDEBAR_BG())
        .bg(rgb(SKY_400))
}

/// EasyUI's AvatarStack (`size="md" overlap="md"`, `justify-start px-2 pt-2 pb-1.5`): the Reactions of `list`, five at
/// most and "+N" for the rest. The one on the left is on top of the one after it, "+N" over them, and the one under the
/// pointer over all.
fn stack(list: &[Listed<'_>], reactions: &Reactions, cx: &Context<Root>) -> impl IntoElement + use<> {
    let shown = &list[..list.len().min(STACK_MAX)];
    let rest = &list[shown.len()..];
    let offset = local_time::offset_seconds((now_ms() / 1000.) as i64);
    let slots = shown.len() + usize::from(!rest.is_empty());
    let width = AVATAR + STEP * slots.saturating_sub(1) as f32;
    let hovered = shown
        .iter()
        .position(|r| reactions.hovered.as_deref() == Some(r.key().as_str()));
    let timing: Timing = if anim::motion_reduced(cx) {
        Tween::TRANSITION.lasting(0).into()
    } else {
        SPRING.into()
    };
    let drawn = |i: usize| avatar(&shown[i], i, hovered == Some(i), reactions, offset, timing, cx);
    // Drawn from the right: what is drawn later lies over what was drawn before.
    let below: Vec<AnyElement> = (0..shown.len())
        .rev()
        .filter(|i| Some(*i) != hovered)
        .map(drawn)
        .collect();
    let more = (!rest.is_empty()).then(|| more(rest, shown.len(), reactions, offset, cx));
    div().pl(px(16.)).pr(px(18.)).pt_2().pb(px(6.)).child(
        div()
            .id("reactions-stack")
            .debug_selector(|| "reactions-stack".into())
            .relative()
            .w(px(width))
            .h(px(AVATAR))
            .children(below)
            .children(more)
            .children(hovered.map(drawn))
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !*over && this.reactions.hovered.take().is_some() {
                    cx.notify();
                }
            })),
    )
}

/// A Reaction of the stack, the `i`th from the left.
fn avatar(
    r: &Listed<'_>,
    i: usize,
    hovered: bool,
    reactions: &Reactions,
    offset: i64,
    timing: Timing,
    cx: &Context<Root>,
) -> AnyElement {
    let key = r.key();
    let (text, emoji) = glyph(r.automation);
    let dim = reactions::dim(r.automation);
    let unread = reactions.is_unread(r);
    let tip = reactions::stack_tip(r.automation, offset);
    let (machine, id) = (r.machine.id.clone(), r.automation.id.clone());
    let selector = format!("reaction-avatar-{key}");
    let over = key.clone();
    let circle = div()
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .overflow_hidden()
        .border_2()
        .border_color(SIDEBAR_BG())
        .bg(SECONDARY())
        .font_weight(FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .child(
            div()
                .when(dim, |b| b.opacity(0.45))
                .line_height(gpui::relative(1.))
                .child(text),
        )
        .with_transition(
            SharedString::from(format!("reaction-rise-{key}")),
            if hovered { 1. } else { 0. },
            timing,
            move |circle, up| {
                let size = AVATAR * (1. + GROW * up);
                let out = (size - AVATAR) / 2.;
                let shadows = if up > 0. {
                    vec![
                        BoxShadow {
                            color: hsla(0., 0., 0.898, 0.4 * up.min(1.)),
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(2.),
                            inset: false,
                        },
                        BoxShadow {
                            color: hsla(0., 0., 0., 0.4 * up.min(1.)),
                            offset: point(px(0.), px(20.)),
                            blur_radius: px(25.),
                            spread_radius: px(-5.),
                            inset: false,
                        },
                    ]
                } else {
                    Vec::new()
                };
                // An emoji a size up from the initials (`text-base` against `text-sm`).
                let font = if emoji { 16. } else { 14. } * (1. + GROW * up);
                circle
                    .left(px(-out))
                    .top(px(-out - RISE * up))
                    .size(px(size))
                    .text_size(px(font))
                    .shadow(shadows)
            },
        );
    div()
        .id(SharedString::from(selector.clone()))
        .debug_selector(move || selector.clone())
        .absolute()
        .top_0()
        .left(px(STEP * i as f32))
        .size(px(AVATAR))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, hovering: &bool, _, cx| {
            // Left: no longer the one hovered, unless another took its place meanwhile.
            let now = if *hovering {
                Some(over.clone())
            } else {
                this.reactions.hovered.clone().filter(|h| *h != over)
            };
            if this.reactions.hovered != now {
                this.reactions.hovered = now;
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |this, _, _, cx| this.open_reaction(&machine, &id, cx)))
        .child(circle)
        .when(unread, |b| {
            b.child(
                unread_dot(10.)
                    .debug_selector(|| "reaction-unread".into())
                    .absolute()
                    .top(px(-1.))
                    .right(px(-1.)),
            )
        })
        .when(hovered, |b| b.child(tooltip(&key, tip)))
        .into_any_element()
}

/// The tooltip above an avatar (gasho-web's, on the page's body): its name, and when it last ran.
fn tooltip(key: &str, text: String) -> impl IntoElement + use<> {
    div().absolute().top_0().left(px(AVATAR / 2.)).size_0().child(
        deferred(
            // Within the window, 8 off its edges, as gasho-web's (the first avatar sits at the sidebar's left edge).
            anchored()
                .anchor(Anchor::BottomCenter)
                .offset(point(px(0.), px(-14.)))
                .snap_to_window_with_margin(px(EDGE))
                .child(enter::fade_in(
                    SharedString::from(format!("reaction-tip-{key}")),
                    div()
                        .debug_selector(|| "reaction-tip".into())
                        .whitespace_nowrap()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(gpui::rgba(0xffffff1a))
                        .bg(rgb(0x121214))
                        .px_2()
                        .py(px(2.))
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(0xffffff))
                        .shadow(TwShadow::Xl.layers())
                        .child(text),
                )),
        )
        .with_priority(2),
    )
}

/// "+N", after the stack's avatars, with the dropdown of the rest under it while it is open.
fn more(rest: &[Listed<'_>], at: usize, reactions: &Reactions, offset: i64, cx: &Context<Root>) -> AnyElement {
    let open = reactions.more_open;
    let button = div()
        .id("reactions-more")
        .debug_selector(|| "reactions-more".into())
        .absolute()
        .top_0()
        .left(px(STEP * at as f32))
        .size(px(AVATAR))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(SIDEBAR_BG())
        .bg(SECONDARY())
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .cursor_pointer()
        .hover_now(|b| b.text_color(FOREGROUND()))
        .when(open, |b| {
            b.shadow(vec![BoxShadow {
                color: alpha(FOREGROUND(), 0x66).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(2.),
                inset: false,
            }])
        })
        .child(format!("+{}", rest.len()))
        // Pressed with the dropdown open, the press is not one outside it: it closes by its button.
        .capture_any_mouse_down(cx.listener(|this, _, _, _| this.reactions.more_pressed = true))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.reactions.more_pressed = false;
                this.toggle_reactions_more(cx);
            }),
        );
    button
        .when(open, |b| {
            b.child(
                div()
                    .absolute()
                    .top_full()
                    .left_0()
                    .size_0()
                    .child(menu(rest, reactions, offset, cx)),
            )
        })
        .into_any_element()
}

/// The dropdown of "+N": the Reactions not in the stack, in the order they ran (the latest at the top), titled
/// 「動いた順」 with how many, as the panels of gasho-web's sidebar are.
fn menu(rest: &[Listed<'_>], reactions: &Reactions, offset: i64, cx: &Context<Root>) -> impl IntoElement + use<> {
    let rows = rest.iter().enumerate().map(|(at, r)| {
        let key = r.key();
        let (text, emoji) = glyph(r.automation);
        let (machine, id) = (r.machine.id.clone(), r.automation.id.clone());
        let selector = format!("reactions-more-{key}");
        let note = match r.automation.last_run_at.filter(|at| *at > 0.) {
            Some(at) => month_day_time(at, offset),
            None => "まだ動いていません".into(),
        };
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector.clone())
            .flex_none()
            .flex()
            .items_center()
            .gap_3()
            .px_2()
            .py(px(6.))
            .rounded(px(RADIUS_XL))
            .cursor_pointer()
            .when(reactions.more_highlight == Some(at), |b| b.bg(SURFACE_RAISED()))
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            .on_mouse_move(cx.listener(move |this, _: &gpui::MouseMoveEvent, _, cx| {
                if this.reactions.more_highlight != Some(at) {
                    this.reactions.more_highlight = Some(at);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.open_reaction(&machine, &id, cx)))
            .child(row_glyph(&text, emoji, reactions::dim(r.automation)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(NEUTRAL_100())
                            .child(r.automation.name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(NEUTRAL_500())
                            .child(note),
                    ),
            )
            .when(reactions.is_unread(r), |b| {
                b.child(div().flex_none().size(px(6.)).rounded_full().bg(rgb(SKY_400)))
            })
    });
    let body = div()
        .id("reactions-more-menu")
        .debug_selector(|| "reactions-more-menu".into())
        .occlude()
        .flex()
        .flex_col()
        .border_1()
        .border_color(gpui::transparent_black())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            if !std::mem::take(&mut this.reactions.more_pressed) {
                this.close_reactions_more(cx);
            }
        }))
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if !*hovered && this.reactions.more_highlight.take().is_some() {
                cx.notify();
            }
        }))
        .child(
            div()
                .min_h(px(40.))
                .flex()
                .items_center()
                .gap_2()
                .pl(px(14.))
                .pr(px(6.))
                .py_1()
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .child("動いた順"),
                )
                .child(
                    div()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded_full()
                        .bg(alpha(FOREGROUND(), 0x14))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(NEUTRAL_400())
                        .child(rest.len().to_string()),
                ),
        )
        .child(
            div()
                .id("reactions-more-rows")
                .flex()
                .flex_col()
                .gap(px(2.))
                .px(px(6.))
                .pb(px(6.))
                .max_h(px(360.))
                .overflow_y_scroll()
                .children(rows),
        );
    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .offset(point(px(0.), px(MENU_GAP)))
            .snap_to_window_with_margin(px(EDGE))
            .child(enter::panel(
                "reactions-more-enter",
                div().w(px(MENU_WIDTH)).flex().flex_col(),
                div()
                    .rounded(px(RADIUS_2XL))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE())
                    .shadow(TwShadow::Xl.layers()),
                body,
            )),
    )
    .with_priority(1)
}

/// A Reaction's emoji or initials in a round tile of 18, as the rows of a list show it (gasho-web's `ReactionGlyph`):
/// the initials on the muted ground, dim while it is paused.
pub(in crate::ui) fn row_glyph(text: &str, emoji: bool, dim: bool) -> gpui::Div {
    div()
        .flex_none()
        .size(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .font_weight(FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .line_height(gpui::relative(1.))
        .when(emoji, |b| b.text_size(px(15.)))
        .when(!emoji, |b| b.text_size(px(10.)).bg(SECONDARY()))
        .when(dim, |b| b.opacity(0.45))
        .child(text.to_owned())
}
