// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is drawn over the page for the comments: the edge of the element picked, the number of each comment by its
//! element, and the bubble a comment is written in. Where they go is told with each frame, so they go with the page.

use std::f32::consts::SQRT_2;

use gasho_gpui::browser::comments::Comment;
use gasho_gpui::browser::{Rect, same_page};
use gasho_gpui::i18n;
use gpui::{AnyElement, Context, Div, FontWeight, PathBuilder, SharedString, canvas, div, point, prelude::*, px};

use super::super::theme::*;
use super::Browser;
use super::look::tool;
use super::page::bounds_of;

const WIDTH: f32 = 296.;
/// The field, and what is under it, inside the border.
const FIELD: f32 = 68.;
const HEIGHT: f32 = FIELD + 42. + BORDER * 2.;
const BORDER: f32 = 1.;
/// How far the bubble is from its element, and from the edges of the page.
const GAP: f32 = 12.;
const MARGIN: f32 = 8.;
/// How near to the bubble's corner its arrow is at the least.
const ARROW_INSET: f32 = 18.;
/// Across a comment's number.
pub(super) const NUMBER: f32 = 22.;

/// Where the bubble goes in a page `page` large, for an element at `rect` of it.
#[derive(Debug, PartialEq)]
struct Place {
    left: f32,
    top: f32,
    width: f32,
    arrow: Option<Arrow>,
}

/// The bubble's arrow: how far off its left, on its top or on its bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Arrow {
    at: f32,
    up: bool,
}

/// Whether `rect` is in a page `page` large, as far as it is seen.
fn is_seen(rect: Rect, page: (f32, f32)) -> bool {
    rect.x < page.0 && rect.x + rect.width > 0. && rect.y < page.1 && rect.y + rect.height > 0.
}

/// Under the element, or over it where there is no room, or else in the page whatever it covers.
fn place(rect: Option<Rect>, page: (f32, f32)) -> Place {
    let width = WIDTH.min(page.0 - MARGIN * 2.);
    let lowest = (page.1 - MARGIN - HEIGHT).max(MARGIN);
    let Some(rect) = rect else {
        return Place {
            left: ((page.0 - width) / 2.).max(MARGIN),
            top: ((page.1 - HEIGHT) / 2.).max(MARGIN),
            width,
            arrow: None,
        };
    };
    let bottom = rect.y + rect.height;
    let middle = (rect.x.max(0.) + (rect.x + rect.width).min(page.0)) / 2.;
    let middle = middle.min(page.0 - MARGIN).max(MARGIN);
    let left = (middle - width / 2.).min(page.0 - MARGIN - width).max(MARGIN);
    let at = (middle - left).min(width - ARROW_INSET).max(ARROW_INSET);
    let (top, up) = if !is_seen(rect, page) {
        (if bottom <= 0. { MARGIN } else { lowest }, None)
    } else if bottom + GAP <= lowest {
        (bottom + GAP, Some(true))
    } else if rect.y - GAP - HEIGHT >= MARGIN {
        (rect.y - GAP - HEIGHT, Some(false))
    } else {
        (lowest, None)
    };
    Place {
        left,
        top,
        width,
        arrow: up.map(|up| Arrow { at, up }),
    }
}

/// Over the page: nothing, while no frame of it is there.
pub(super) fn render(browser: &Browser, cx: &Context<Browser>) -> Option<AnyElement> {
    let (area, _) = browser.area?;
    let space = browser.space()?;
    let page = (f32::from(area.size.width), f32::from(area.size.height));
    let within = |rect: Rect| {
        let rect = space.rect_to_window(rect);
        Rect {
            x: rect.x - f32::from(area.left()),
            y: rect.y - f32::from(area.top()),
            ..rect
        }
    };
    let open = browser.open()?;
    let comments = &browser.comments;
    let bubble = comments.bubble.as_ref();
    let picked = match bubble {
        Some(bubble) => bubble.place,
        None => (open.pick.as_ref())
            .and_then(|pick| pick.over.as_ref())
            .map(|over| over.rect),
    };
    let hovered = (comments.hovered.as_deref()).and_then(|id| browser.mark_place(id));
    let url = open.page().map_or("", |tab| tab.url.as_str());
    let mut numbers: Vec<AnyElement> = Vec::new();
    let mut on_same: Vec<&[String]> = Vec::new();
    for (i, comment) in browser.comments_shown().into_iter().enumerate() {
        if !same_page(&comment.element.url, url) {
            continue;
        }
        let Some(rect) = browser.mark_place(&comment.id).map(within) else {
            continue;
        };
        if !is_seen(rect, page) {
            continue;
        }
        // Those on one element are beside each other.
        let before = (on_same.iter())
            .filter(|selector| **selector == comment.element.selector)
            .count();
        on_same.push(&comment.element.selector);
        let left = (rect.x + rect.width - 5. - before as f32 * 24.)
            .max(2.)
            .min(page.0 - 24.);
        let top = (rect.y - 15.).max(2.);
        let lit = bubble.is_some_and(|bubble| bubble.id == comment.id);
        numbers.push(
            render_mark(comment, i + 1, lit, cx)
                .left(px(left))
                .top(px(top))
                .into_any_element(),
        );
    }
    Some(
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .children(hovered.map(|rect| edge(within(rect))))
            .children(picked.map(|rect| edge(within(rect)).debug_selector(|| "browser-picked".into())))
            .children(numbers)
            .children(bubble.map(|bubble| {
                render_bubble(
                    browser,
                    bubble.edits.is_some(),
                    place(bubble.place.map(within), page),
                    cx,
                )
            }))
            .into_any_element(),
    )
}

/// The edge of an element of the page, in the same color in every theme: the page has its own.
fn edge(rect: Rect) -> Div {
    let bounds = bounds_of(rect);
    div()
        .absolute()
        .left(bounds.left())
        .top(bounds.top())
        .w(bounds.size.width)
        .h(bounds.size.height)
        .border(px(1.5))
        .border_color(SKY_400.on_dark())
        .bg(alpha(SKY_400, 0x24))
        .rounded(px(3.))
}

/// The number of a comment in the stack.
pub(super) fn number(number: usize, lit: bool) -> Div {
    div()
        .flex_none()
        .size(px(NUMBER))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(if lit { FOREGROUND() } else { PRIMARY() })
        .text_color(if lit { BACKGROUND() } else { PRIMARY_FG() })
        .text_size(px(11.))
        .line_height(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(number.to_string())
}

fn render_mark(comment: &Comment, count: usize, lit: bool, cx: &Context<Browser>) -> impl Styled + IntoElement + use<> {
    let id = comment.id.clone();
    let name = format!("browser-pin-{id}");
    let seen = name.clone();
    number(count, lit)
        .id(SharedString::from(name))
        .debug_selector(move || seen)
        .absolute()
        .occlude()
        .cursor_pointer()
        .shadow(vec![
            css_shadow(0., 4., 6., 0., alpha(0x000000, 0x44)),
            css_shadow(0., 0., 0., 2., rgb(0x0a0a0a)),
        ])
        .on_click(cx.listener(move |browser, _, _, cx| browser.press_mark(&id, cx)))
}

fn render_bubble(browser: &Browser, edits: bool, place: Place, cx: &Context<Browser>) -> impl IntoElement + use<> {
    let comments = &browser.comments;
    let now = comments.post_now;
    let can = !comments.field.read(cx).text().trim().is_empty();
    let id = comments
        .bubble
        .as_ref()
        .map(|bubble| bubble.id.clone())
        .unwrap_or_default();
    let label = match (now, edits) {
        (true, _) => "browser-comment-post",
        (false, true) => "common-save",
        (false, false) => "browser-comment-put",
    };
    div()
        .id("browser-bubble")
        .debug_selector(|| "browser-bubble".into())
        .absolute()
        .left(px(place.left))
        .top(px(place.top))
        .w(px(place.width))
        .h(px(HEIGHT))
        // What is under it has neither its presses nor the wheel.
        .occlude()
        .flex()
        .flex_col()
        .rounded(px(14.))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .shadow(TwShadow::Xl.layers())
        .child(
            div()
                .flex_none()
                .h(px(FIELD))
                .pt_3()
                .px(px(14.))
                .pb_1()
                .overflow_hidden()
                .child(comments.field.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .pt(px(6.))
                .pr_2()
                .pb_2()
                .pl_3()
                .child(
                    div()
                        .id("browser-bubble-now")
                        .debug_selector(|| "browser-bubble-now".into())
                        .flex_none()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .tw_text_xs()
                        .child(switch("browser-bubble-switch", now, true))
                        .child(i18n::text("browser-comment-post-now"))
                        .on_click(cx.listener(|browser, _, _, cx| browser.toggle_post_now(cx))),
                )
                .child(div().flex_1())
                .when(edits, |b| {
                    b.child(
                        tool(
                            "browser-bubble-delete",
                            "trash-2",
                            (28., 14., RADIUS_MD),
                            i18n::text("browser-comment-delete"),
                            false,
                            true,
                        )
                        .on_click(cx.listener(move |browser, _, _, cx| browser.delete_comment(&id, cx))),
                    )
                })
                .child(
                    button("browser-bubble-add", i18n::text(label), can)
                        .debug_selector(|| "browser-bubble-add".into())
                        .h(px(28.))
                        .rounded(px(RADIUS_LG))
                        .tw_text_xs()
                        .when(can, |b| {
                            b.on_click(cx.listener(|browser, _, _, cx| browser.put_comment(cx)))
                        }),
                ),
        )
        .children(place.arrow.map(render_arrow))
}

/// An 8px square turned 45°, its middle on the bubble's border, whose outer edges have the border's color.
fn render_arrow(arrow: Arrow) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |inside, (), window, _| {
            let half = 4. * SQRT_2;
            // Pointing up, or down.
            let (y, out) = if arrow.up {
                (f32::from(inside.top()), -1.)
            } else {
                (f32::from(inside.bottom()), 1.)
            };
            let x = f32::from(inside.left()) - BORDER + arrow.at;
            let corner = |x: f32, y: f32| point(px(x), px(y));
            let mut fill = PathBuilder::fill();
            fill.move_to(corner(x, y + out * half));
            fill.line_to(corner(x + half, y));
            fill.line_to(corner(x, y - out * half));
            fill.line_to(corner(x - half, y));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, SURFACE());
            }
            // A border is drawn inside the edge: its middle is half its width in.
            let inset = BORDER / 2. * SQRT_2;
            let mut edge = PathBuilder::stroke(px(BORDER));
            edge.move_to(corner(x - half + inset, y));
            edge.line_to(corner(x, y + out * (half - inset)));
            edge.line_to(corner(x + half - inset, y));
            if let Ok(path) = edge.build() {
                window.paint_path(path, border());
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: (f32, f32) = (600., 500.);

    fn rect(x: f32, y: f32) -> Option<Rect> {
        Some(Rect {
            x,
            y,
            width: 80.,
            height: 30.,
        })
    }

    #[test]
    fn the_bubble_is_by_its_element_and_in_the_page() {
        let under = place(rect(260., 100.), PAGE);
        assert_eq!((under.left, under.top), (152., 142.));
        assert_eq!(under.arrow, Some(Arrow { at: 148., up: true }));
        let over = place(rect(260., 400.), PAGE);
        assert_eq!(over.top, 400. - GAP - HEIGHT);
        assert_eq!(over.arrow, Some(Arrow { at: 148., up: false }));
        // At the page's edge, the arrow stays at the element.
        let edge = place(rect(500., 100.), PAGE);
        assert_eq!(edge.left, 600. - MARGIN - WIDTH);
        assert_eq!(edge.arrow.unwrap().at, 540. - edge.left);
        // Scrolled out of what is seen, or nowhere: in the page, pointing at nothing.
        for gone in [rect(260., -300.), rect(260., 900.), None] {
            let gone = place(gone, PAGE);
            assert_eq!(gone.arrow, None);
            assert!(gone.top >= MARGIN && gone.top + HEIGHT <= PAGE.1 - MARGIN);
        }
        // One as high as the page has the bubble over it.
        let tall = Rect {
            x: 0.,
            y: -10.,
            width: 600.,
            height: 700.,
        };
        assert_eq!(place(Some(tall), PAGE).top, 500. - MARGIN - HEIGHT);
        // In a narrow page it is as wide as there is room for.
        assert_eq!(place(rect(0., 0.), (280., 500.)).width, 264.);
    }
}
