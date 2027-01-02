// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's Reactions (the trial feature `reactions`, 4rtofl/Gasho.Epic#823), as gasho-web's
//! `components/reactions-sidebar.tsx` and its copy of EasyUI's AvatarStack draw them: under the items, the heading
//! 「Reactions」 (which opens the conversation opened last) with the ▸／▾ that folds what is under it, and the stack
//! (egpui's AvatarStack) of every working server's Reactions in the order they ran (the latest on the left, on top),
//! five at most; the rest are in the dropdown of "+N", in the same order. Each shows its emoji or its name's initials,
//! dim while it is paused, with a blue dot while it has posts not read on this machine, and its name and when it last
//! ran in its tooltip; under the pointer it rises and grows. Pressed, it opens its conversation. Folded to its icons,
//! the sidebar has a row of its own in their place, with the same dot.

use crate::ui::touch::ScrollsDown as _;
use egpui::SidebarLook;
use egpui::motion::{Easing, Tween};
use egpui::{AvatarStack, AvatarStackItem, AvatarStackOverlap, AvatarStackSize, AvatarStackTooltipMotion};
use gasho_gpui::automation::{glyph, month_day_time};
use gasho_gpui::i18n;
use gasho_gpui::local_time;
use gasho_gpui::usage::now_ms;
use gpui::{
    Anchor, AnyElement, BoxShadow, Context, FontWeight, MouseButton, MouseDownEvent, SharedString, anchored, deferred,
    div, hsla, point, prelude::*, px,
};

use super::super::anim::{self, HoverColorsExt, Turn};
use super::super::enter;
use super::super::icons::icon;
use super::super::reactions::{self, Listed, Reactions, STACK_MAX};
use super::super::tab_stops::{KeyedExt, Stop, act};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_100, NEUTRAL_400, RADIUS_2XL, RADIUS_MD, RADIUS_XL,
    SECONDARY, SIDEBAR_BG, SIDEBAR_BORDER, SKY_400, SUBTLE_FG, SUBTLE_ON_GRAY, SURFACE, Shade, TwShadow, TwText, alpha,
    border, rgb, row_hover_bg, selected_bg, selected_fg, selected_subtle_fg, shadow,
};
use super::super::{Live, Root, tooltip, touch};
use super::view::SidebarView;
use super::{item_row, row_text, slot};

/// An avatar's size (`md`, `h-9 w-9`).
const AVATAR: f32 = 36.;
/// The dropdown of "+N" (`w-64`), 4px under it (`sideOffset={4}`), 8px off the window's edges.
const MENU_WIDTH: f32 = 256.;
const MENU_GAP: f32 = 4.;
const EDGE: f32 = 8.;
/// The group of the ▸／▾ beside 「Reactions」, which lights its chevron up.
const FOLD: &str = "reactions-fold";

/// The heading 「Reactions」 and the stack under it, in the full sidebar, with the ▸／▾ that folds the stack, as a group's
/// heading folds its rows (4rtofl/Gasho.Epic#950). `open`: the Reactions screen is open.
pub(in crate::ui) fn section(
    live: &Live,
    reactions: &Reactions,
    open: bool,
    state: &SidebarView,
    narrow: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let folded = state.reactions_folded;
    let stop = |id: &'static str| state.stops.stop(id, cx);
    let list = reactions::by_last_run(reactions::listed(live));
    let heading = div()
        .debug_selector(|| "reactions-heading".into())
        .flex()
        .items_center()
        .gap_1()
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
                .rounded(px(4.))
                .tw_text_xs()
                .cursor_pointer()
                .text_color(if open { selected_fg(FOREGROUND()) } else { SUBTLE_FG() })
                .hover_now(|b| if open { b } else { b.text_color(FOREGROUND()) })
                .on_click(cx.listener(|this, _, _, cx| this.open_reactions(cx)))
                .child("Reactions")
                .keyed(&stop("reactions-title"), act(cx, |this, _, cx| this.open_reactions(cx))),
        )
        .child(fold_button(folded, &stop("reactions-fold"), cx));
    let body = if folded {
        None
    } else if list.is_empty() {
        let none = div()
            .debug_selector(|| "reactions-none".into())
            .px(px(18.))
            .pb_1()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text("sidebar-reactions-none"))
            .into_any_element();
        Some(none)
    } else {
        let stack = stack(&list, reactions, cx);
        // The name of the one touched; the drawer goes as one is, for the Reaction to be seen.
        Some(if narrow { stack } else { touch::stays(stack) }.into_any_element())
    };
    div().flex().flex_col().child(heading).children(body).into_any_element()
}

/// The ▸ beside 「Reactions」, turned to ▾ while their stack shows, lit under the pointer as a group's chevron is.
fn fold_button(folded: bool, stop: &Stop, cx: &Context<Root>) -> impl IntoElement + use<> {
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
        .tooltip(tooltip::text(i18n::text(if folded {
            "sidebar-reactions-unfold"
        } else {
            "sidebar-reactions-fold"
        })))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_fold_reactions(cx)))
        .hover_group(FOLD)
        .hover_now(|b| b.bg(row_hover_bg(SECONDARY())))
        .child(anim::chevron_lit(
            "reactions-chevron",
            Turn::Quarter,
            !folded,
            14.,
            row_text(),
            FOLD,
            gasho_gpui::motion::Tween::TRANSITION.lasting(200),
        ))
        .keyed(stop, act(cx, |this, _, cx| this.toggle_fold_reactions(cx)))
}

/// The row of the Reactions in the sidebar folded to its icons: the smile, named 「Reactions」 beside it, with the blue
/// dot at its top right while one of them has posts not read.
pub(in crate::ui) fn folded_row(
    live: &Live,
    reactions: &Reactions,
    open: bool,
    look: &SidebarLook,
    stop: &Stop,
    cx: &Context<Root>,
) -> AnyElement {
    let unread = reactions::listed(live).iter().any(|r| reactions.is_unread(r));
    div()
        .flex()
        .flex_col()
        .child(div().mx(px(10.)).my_2().h(px(1.)).bg(SIDEBAR_BORDER()))
        .child(
            item_row(look, "nav-reactions", Some("Reactions".into()))
                // The page of the Reactions is the open one, as 「自動処理」 is, which has the ground that glides.
                .when(open, |b| b.bg(selected_bg(SECONDARY())))
                .content(move |color| {
                    let color = if open { selected_fg(FOREGROUND()).into() } else { color };
                    slot(div().relative().child(icon("smile", 18., color)).when(unread, |b| {
                        b.child(
                            unread_dot(10.)
                                .debug_selector(|| "nav-reactions-unread".into())
                                .absolute()
                                .top(px(-3.))
                                .right(px(-3.)),
                        )
                    }))
                    .into_any_element()
                })
                .on_click(cx.listener(|this, _, _, cx| this.open_reactions(cx)))
                .keyed(stop, act(cx, |this, _, cx| this.open_reactions(cx))),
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

/// EasyUI's AvatarStack (`size="md" overlap="md"`, `justify-start px-2 pt-2 pb-1.5`), egpui's: the Reactions of
/// `list`, five at most and "+N" for the rest.
fn stack(list: &[Listed<'_>], reactions: &Reactions, cx: &Context<Root>) -> gpui::Div {
    let rest = &list[list.len().min(STACK_MAX)..];
    let offset = local_time::offset_seconds((now_ms() / 1000.) as i64);
    let items: Vec<AvatarStackItem> = list
        .iter()
        .map(|r| {
            let (text, emoji) = glyph(r.automation);
            AvatarStackItem::new(r.key())
                .fallback(text)
                .emoji(emoji)
                .dim(reactions::dim(r.automation))
                .dot(reactions.is_unread(r))
                .tip(reactions::stack_tip(r.automation, offset))
        })
        .collect();
    // What a circle's id opens.
    let opened: Vec<(String, String, String)> = list
        .iter()
        .map(|r| (r.key(), r.machine.id.clone(), r.automation.id.clone()))
        .collect();
    let root = cx.entity().downgrade();
    // Pressed with the dropdown open, the press is not one outside it: it closes by its button.
    let pressing = cx.listener(|this, _: &MouseDownEvent, _, _| this.reactions.more_pressed = true);
    let pressed = cx.listener(|this, _: &MouseDownEvent, _, cx| {
        this.reactions.more_pressed = false;
        this.toggle_reactions_more(cx);
    });
    let open = reactions.more_open;
    let dropdown = (open && !rest.is_empty()).then(|| menu(rest, reactions, offset, cx).into_any_element());
    let avatars = AvatarStack::new("reactions-stack", items)
        .size(AvatarStackSize::Md)
        .overlap(AvatarStackOverlap::Md)
        .max(STACK_MAX)
        .animated(!anim::motion_reduced(cx))
        .on_click(move |key, _, cx| {
            if let Some((_, machine, id)) = opened.iter().find(|(k, ..)| k.as_str() == key.as_str()) {
                root.update(cx, |this, cx| this.open_reaction(machine, id, cx)).ok();
            }
        })
        .more_open(open)
        .wrap_more(move |circle, _, _| {
            div()
                .id("reactions-more")
                .debug_selector(|| "reactions-more".into())
                .relative()
                .size_full()
                .capture_any_mouse_down(pressing)
                .on_mouse_down(MouseButton::Left, pressed)
                .child(circle)
                // 4px under the circle, from inside its 2px border.
                .children(dropdown.map(|dropdown| {
                    div()
                        .absolute()
                        .top(px(AVATAR - 2.))
                        .left(px(2.))
                        .size_0()
                        .child(dropdown)
                }))
        })
        .colors(|c| {
            c.circle = SECONDARY().into();
            c.text = MUTED_ON_GRAY().into();
            c.border = SIDEBAR_BG().into();
            c.dot = rgb(SKY_400).into();
            c.more_hover_text = FOREGROUND().into();
            c.more_ring = alpha(FOREGROUND(), 0x66).into();
            c.tooltip_background = rgb(0x121214).into();
            c.tooltip_text = rgb(0xffffff).into();
            c.tooltip_border = gpui::rgba(0xffffff1a).into();
            // The ring of the lifted circle is the first of its shadows.
            c.ring = gpui::transparent_black();
            c.lift_shadow = vec![
                BoxShadow {
                    color: alpha(Shade::new(0xe5e5e5, 0x262626), 0x66).into(),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: false,
                },
                BoxShadow {
                    color: shadow(hsla(0., 0., 0., 0.4)),
                    offset: point(px(0.), px(20.)),
                    blur_radius: px(25.),
                    spread_radius: px(-5.),
                    inset: false,
                },
            ];
        })
        .shadow_follows_lift(true)
        .metrics(|m| {
            // The initials' line is as high as their letters (`leading-none`), an emoji a size up from them. egpui
            // puts a one-character emoji's shape in the circle's middle where the platform tells the glyph's shape
            // (macOS, Windows), so its line's height does not move it (4rtofl/Gasho.GPUI#564).
            m.line_height = 14.;
            m.emoji_font_size = 16.;
            m.emoji_line_height = 16.;
            m.tooltip_radius = 6.;
            m.tooltip_priority = 2;
        })
        .tooltip_motion(AvatarStackTooltipMotion::Fade(Tween::new(0.15, Easing::CSS_EASE)))
        .tooltip_arrow(false)
        // Within the window, 8 off its edges, as gasho-web's (the first avatar sits at the sidebar's left edge).
        .tooltip_in_window(px(EDGE));
    div()
        .debug_selector(|| "reactions-stack".into())
        .pl(px(16.))
        .pr(px(18.))
        .pt_2()
        .pb(px(6.))
        .child(avatars)
}

/// The dropdown of "+N": the Reactions not in the stack, in the order they ran (the latest at the top), titled
/// 「動いた順」 with how many, as the panels of gasho-web's sidebar are.
fn menu(rest: &[Listed<'_>], reactions: &Reactions, offset: i64, cx: &Context<Root>) -> impl IntoElement + use<> {
    let rows = rest.iter().enumerate().map(|(at, r)| {
        let key = r.key();
        let (text, emoji) = glyph(r.automation);
        let (machine, id) = (r.machine.id.clone(), r.automation.id.clone());
        let selector = format!("reactions-more-{key}");
        let current = reactions.more_highlight == Some(at);
        let note = match r.automation.last_run_at.filter(|at| *at > 0.) {
            Some(at) => month_day_time(at, offset),
            None => i18n::text("sidebar-reactions-not-run").into(),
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
            .when(current, |b| b.bg(selected_bg(HIGHLIGHT())))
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
                            .text_color(if current {
                                selected_fg(NEUTRAL_100())
                            } else {
                                NEUTRAL_100()
                            })
                            .child(r.automation.name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(if current {
                                selected_subtle_fg(SUBTLE_ON_GRAY())
                            } else {
                                SUBTLE_ON_GRAY()
                            })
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
                        .child(i18n::text("sidebar-reactions-by-run")),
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
                .scroll_down()
                .track_scroll(&reactions.more_scroll)
                .children(rows),
        );
    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .offset(point(px(0.), px(MENU_GAP)))
            .snap_to_window_with_margin(px(EDGE))
            .child(touch::fit(
                enter::panel(
                    "reactions-more-enter",
                    div().w(px(MENU_WIDTH)).flex().flex_col(),
                    div()
                        .rounded(px(RADIUS_2XL))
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
        .text_color(MUTED_ON_GRAY())
        .line_height(gpui::relative(1.))
        .when(emoji, |b| b.text_size(px(15.)))
        .when(!emoji, |b| b.text_size(px(10.)).bg(SECONDARY()))
        .when(dim, |b| b.opacity(0.45))
        .child(text.to_owned())
}
