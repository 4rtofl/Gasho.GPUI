// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「コメントを追加」 in the bar, with its menu, and the stack of the comments beside the page.
//!
//! The button is made here and not of [`super::super::split_button`]: egpui's takes a text alone for its label, and has
//! neither an icon, nor a count by its arrow, nor items that cannot be picked.

use gasho_gpui::browser::comments::Comment;
use gasho_gpui::browser::{address, same_page};
use gasho_gpui::i18n;
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Stateful, div, prelude::*, px};

use super::super::anchored_list::{AnchoredList, Side};
use super::super::anim::{GroupHoverExt, HoverColorsExt, Hovered};
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::touch::ScrollsDown as _;
use super::super::{Root, tooltip};
use super::look::{panel_width, tool};
use super::{BarMenu, bubble};

pub(super) const WIDTH: f32 = 264.;
/// Under this width of the page beside it, the stack lies over the page.
const PAGE_WIDTH: f32 = 320.;
const MENU: f32 = 208.;

/// Whether the stack, were it open, would lie over the page.
pub(super) fn lies_over(root: &Root) -> bool {
    panel_width(root) - WIDTH < PAGE_WIDTH
}

/// 「コメントを追加」 (`wide`, with its name), and the arrow that opens its menu; `has_page`, there is one to comment on.
pub(super) fn split(root: &Root, has_page: bool, wide: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let picking = root.picking();
    let open = root.browser.menu == Some(BarMenu::Comments);
    let count = root.comments_shown().len();
    let title = if picking {
        i18n::text("browser-comment-end")
    } else {
        i18n::text("browser-comment-add")
    };
    let half = |id: &'static str| {
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h_full()
            .flex()
            .items_center()
            .gap(px(6.))
    };
    div()
        .relative()
        .flex_none()
        .mr_1()
        .child(
            div()
                .h(px(32.))
                .flex()
                .rounded(px(17.))
                .border_1()
                .border_color(border_hover())
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(
                    half("browser-comment")
                        .px(px(if wide { 11. } else { 8. }))
                        .rounded_l(px(16.))
                        .when(picking, |b| b.bg(SURFACE_RAISED()))
                        .when(!has_page, |b| b.opacity(0.5))
                        .when(has_page, |b| {
                            b.cursor_pointer()
                                .on_click(cx.listener(|root, _, _, cx| root.toggle_picking(cx)))
                        })
                        .when(picking || !wide, |b| b.tooltip(tooltip::text(title)))
                        .hover_now(move |b| if has_page { b.bg(SURFACE_RAISED()) } else { b })
                        .child(icon("message-circle", 14., FOREGROUND()))
                        .when(wide, |b| b.child(i18n::text("browser-comment-add"))),
                )
                .child(
                    half("browser-comment-more")
                        .px_2()
                        .rounded_r(px(16.))
                        .border_l_1()
                        .border_color(border_hover())
                        .cursor_pointer()
                        .when(open, |b| b.bg(SURFACE_RAISED()))
                        .on_click(cx.listener(|root, _, _, cx| root.toggle_browser_menu(BarMenu::Comments, cx)))
                        .hover_now(|b| b.bg(SURFACE_RAISED()))
                        .when(count > 0, |b| {
                            b.child(
                                div()
                                    .debug_selector(|| "browser-comment-count".into())
                                    .min_w(px(16.))
                                    .h(px(16.))
                                    .px_1()
                                    .flex()
                                    .justify_center()
                                    .rounded(px(9.))
                                    .bg(PRIMARY())
                                    .text_color(PRIMARY_FG())
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(count.to_string()),
                            )
                        })
                        .child(icon(
                            if open { "chevron-up" } else { "chevron-down" },
                            14.,
                            FOREGROUND(),
                        )),
                ),
        )
        .when(open, |b| b.child(div().absolute().inset_0().child(menu(root, cx))))
}

pub(super) fn menu_row(id: &'static str, label: impl Into<SharedString>, enabled: bool) -> Hovered<Stateful<Div>> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .debug_selector(move || id.into())
        .w_full()
        .min_h(px(28.))
        .flex()
        .items_center()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .tw_text_xs()
        .text_color(NEUTRAL_100())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.4))
        .child(label)
        .hover_now(move |b| if enabled { b.bg(SURFACE_HOVER()) } else { b })
}

fn menu(root: &Root, cx: &Context<Root>) -> impl IntoElement + use<> {
    let stack = if root.browser.comments.shown {
        "browser-comments-hide"
    } else {
        "browser-comments-show"
    };
    let can = root.can_post_comments();
    let rows = vec![
        menu_row("browser-comment-stack", i18n::text(stack), true)
            .on_click(cx.listener(|root, _, _, cx| root.toggle_stack(cx)))
            .into_any_element(),
        menu_row("browser-comment-post-all", i18n::text("browser-comments-post-all"), can)
            .when(can, |b| {
                b.on_click(cx.listener(|root, _, _, cx| root.post_all_comments(cx)))
            })
            .into_any_element(),
    ];
    AnchoredList::new(
        "browser-comment-menu",
        Side::Roomier,
        MENU,
        &root.browser.menu_scroll,
        rows,
    )
    .on_mouse_down_out(cx.listener(|root, _, _, cx| root.dismiss_browser_menu(cx)))
}

/// The stack at the panel's right: beside the page, or `over` it where there is no room for both.
pub(super) fn render(root: &Root, over: bool, cx: &Context<Root>) -> AnyElement {
    let comments = root.comments_shown();
    let url = (root.browser.open().and_then(|open| open.page())).map_or("", |tab| tab.url.as_str());
    let rows: Vec<AnyElement> = (comments.iter().enumerate())
        .map(|(i, comment)| render_row(root, i + 1, comment, same_page(&comment.element.url, url), cx))
        .collect();
    let can = root.can_post_comments();
    let scroll = &root.browser.comments.scroll;
    let empty = rows.is_empty();
    div()
        .id("browser-stack")
        .debug_selector(|| "browser-stack".into())
        .flex_none()
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .border_l_1()
        .border_color(border())
        .bg(BACKGROUND())
        .map(|b| {
            if over {
                b.absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .occlude()
                    .shadow(TwShadow::Xl.layers())
            } else {
                b.h_full()
            }
        })
        .child(
            div()
                .flex_none()
                .h(px(40.))
                .flex()
                .items_center()
                .justify_between()
                .pl_4()
                .pr_2()
                .border_b_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "browser-comments-count",
                    [("count", comments.len().into())],
                ))
                .child(
                    tool(
                        "browser-stack-close",
                        "x",
                        (28., 14., RADIUS_MD),
                        i18n::text("common-close"),
                        false,
                        true,
                    )
                    .on_click(cx.listener(|root, _, _, cx| root.toggle_stack(cx))),
                ),
        )
        .child(
            div().flex_1().min_h_0().flex().flex_col().child(
                div()
                    .id("browser-stack-list")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .track_scroll(scroll)
                    .child(div().p_2().children(rows).when(empty, |b| {
                        b.child(
                            div()
                                .p_2()
                                .text_size(px(13.))
                                .line_height(px(20.))
                                .text_color(MUTED_FG())
                                .child(i18n::text("browser-comments-none")),
                        )
                    }))
                    .scrollbars()
                    .handle(scroll),
            ),
        )
        .when(!empty, |b| {
            b.child(
                div().flex_none().p_2().border_t_1().border_color(border()).child(
                    button("browser-stack-post", i18n::text("browser-comments-post-all-now"), can)
                        .debug_selector(|| "browser-stack-post".into())
                        .w_full()
                        .rounded(px(RADIUS_LG))
                        .tw_text_xs()
                        .when(can, |b| {
                            b.on_click(cx.listener(|root, _, _, cx| root.post_all_comments(cx)))
                        }),
                ),
            )
        })
        .into_any_element()
}

fn render_row(root: &Root, count: usize, comment: &Comment, here: bool, cx: &Context<Root>) -> AnyElement {
    let id = comment.id.clone();
    let name = SharedString::from(format!("browser-stack-{id}"));
    let seen = name.clone();
    let on_its_way = !comment.is_kept() && !comment.is_unknown();
    let lit = (root.browser.comments.bubble.as_ref()).is_some_and(|bubble| bubble.id == id);
    let place = (!here).then(|| {
        let (host, rest) = address::parts(&comment.element.url);
        format!("{host}{rest}")
    });
    let line = |size: f32, height: f32| div().truncate().text_size(px(size)).line_height(px(height));
    let (opened, hovered, deleted) = (id.clone(), id.clone(), id.clone());
    let delete = format!("browser-stack-delete-{id}");
    let delete_seen = delete.clone();
    div()
        .id(name.clone())
        .debug_selector(move || seen.to_string())
        .flex()
        .items_start()
        .gap_1()
        .py_2()
        .pl_2()
        .pr_1()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .when(lit, |b| b.bg(SURFACE_RAISED()))
        // On its way: there is nothing to do with it until it is known whether it was taken.
        .when(on_its_way, |b| b.opacity(0.5))
        .on_click(cx.listener(move |root, _, _, cx| root.open_comment(&opened, cx)))
        .on_hover(cx.listener(move |root, over: &bool, _, cx| {
            let now = &mut root.browser.comments.hovered;
            if *over {
                *now = Some(hovered.clone());
            } else {
                now.take_if(|now| *now == hovered);
            }
            root.browser_changed(cx);
        }))
        .child(bubble::number(count, false))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .ml(px(6.))
                .child(
                    line(12., 22.)
                        .font_family(MONO)
                        .text_color(MUTED_FG())
                        .child(comment.element.label.clone()),
                )
                .children(place.map(|place| line(11., 14.).text_color(SUBTLE_FG()).child(place)))
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(20.))
                        .child(comment.text.clone()),
                )
                .when(comment.is_unknown(), |b| {
                    b.child(
                        line(11., 16.)
                            .text_color(rgb(AMBER_400))
                            .child(i18n::text("browser-comment-maybe-sent")),
                    )
                }),
        )
        .when(!on_its_way, |b| {
            b.child(
                div()
                    .id(SharedString::from(delete))
                    .debug_selector(move || delete_seen)
                    .flex_none()
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .opacity(0.)
                    .tooltip(tooltip::text(i18n::text("browser-comment-delete")))
                    .on_click(cx.listener(move |root, _, _, cx| {
                        cx.stop_propagation();
                        root.delete_comment(&deleted, cx);
                    }))
                    .child(icon("trash-2", 14., MUTED_FG()))
                    .hover_now(|b| b.bg(SURFACE_HOVER()))
                    .group_hover_now(name.clone(), |b| b.opacity(1.)),
            )
        })
        .hover_group(name)
        .hover_now(|b| b.bg(SURFACE_RAISED()))
        .into_any_element()
}
