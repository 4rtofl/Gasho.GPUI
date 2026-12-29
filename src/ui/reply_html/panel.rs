// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The panel beside the conversation with the pages of a card, as the IntegratedBrowser's is: the tabs, the bar with
//! where the page came from, and the page, which scrolls there.

use gasho_gpui::html::Place;
use gasho_gpui::i18n;
use gpui::{AnyElement, Bounds, Context, Div, Pixels, SharedString, Stateful, Window, div, prelude::*, px};

use super::super::anim::{HoverColors, HoverColorsExt, Hovered};
use super::super::browser_panel::tool;
use super::super::focus_ring::FocusRingExt;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::tab_stops::{BUTTON_KEYS, KeyedExt, Stop, act};
use super::super::theme::*;
use super::super::touch::ScrollsAcross as _;
use super::super::{Root, traffic_lights, window_controls};
use super::card::{bordered, ground, offline_says, theme_button, trouble};
use super::cards::{Card, Key, View};
use super::page::{Shown, act_on, select_of, surface};

/// The panel, `alone` in the conversation's place while the window is narrow.
pub(in crate::ui) fn render(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    if !root.html_shown() {
        return div().into_any_element();
    }
    if std::mem::take(&mut root.html.focus_side) {
        let focus = {
            let cards = root.html.cards.borrow();
            cards
                .side()
                .and_then(|key| cards.get(key))
                .map(|card| card.focus.clone())
        };
        if let Some(focus) = focus {
            window.focus(&focus, cx);
        }
    }
    root.sync_html_focus(window, cx);
    let root = &*root;
    let cards = root.html.cards.borrow();
    let Some((key, card)) = cards.side().and_then(|key| Some((key, cards.get(key)?))) else {
        return div().into_any_element();
    };
    let alone = root.panel_alone();
    div()
        .debug_selector(|| "html-panel".into())
        .track_focus(&root.html.panel)
        .size_full()
        .flex()
        .flex_col()
        .child(tabs(root, key, card, alone, cx))
        .child(bar(root, key, card, alone, cx))
        .child(body(root, key, card, (cards.offline(), cards.side_area()), cx))
        .into_any_element()
}

fn stop(root: &Root, id: impl Into<SharedString>, cx: &Context<Root>) -> Option<Stop> {
    Some(root.detail_ref()?.stops.stop(id, cx))
}

/// The button `id` doing `f`, which the keys come to as well.
fn button(
    root: &Root,
    button: Hovered<Stateful<Div>>,
    id: &'static str,
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + Clone + 'static,
) -> AnyElement {
    let does = f.clone();
    let button = button.on_click(cx.listener(move |root, _, window, cx| does(root, window, cx)));
    match stop(root, id, cx) {
        Some(stop) => button.relative().keyed(&stop, act(cx, f)).into_any_element(),
        None => button.into_any_element(),
    }
}

fn tabs(root: &Root, key: &Key, card: &Card, alone: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    // As the IntegratedBrowser's: only in the conversation's place is the panel under the window's buttons.
    let controls = alone && window_controls::shown();
    let lights = alone && traffic_lights::over_window();
    let pages = card.pages();
    let shown = card.page_id().unwrap_or_default();
    let single = pages.len() < 2;
    let list: Vec<AnyElement> = (pages.iter())
        .map(|(id, title)| {
            let on = id == shown;
            let color = if on { FOREGROUND() } else { MUTED_FG() };
            let (picked, seen) = (id.clone(), format!("html-panel-tab-{id}"));
            let tab = div()
                .id(key.id(&format!("panel-tab-{id}")))
                .debug_selector(move || seen)
                .relative()
                .flex_none()
                .h(px(36.))
                .max_w(px(224.))
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .tw_text_xs()
                .text_color(color)
                .when(single, |b| b.child(icon("file-code", 14., MUTED_FG())))
                .child(div().min_w_0().truncate().child(title.clone()))
                .when(on, |b| {
                    b.child(
                        div()
                            .absolute()
                            .left(px(6.))
                            .right(px(6.))
                            .bottom_0()
                            .h(px(2.))
                            .rounded_full()
                            .bg(FOREGROUND()),
                    )
                });
            let stop = stop(root, key.id(&format!("panel-tab-{id}")), cx).filter(|_| !single);
            let Some(stop) = stop else {
                return tab.into_any_element();
            };
            let pick = act_on(key, cx, move |root, key, _, cx| {
                root.with_html(cx, |cards| cards.pick_page(key, &picked));
            });
            stop.presses(tab.cursor_pointer(), BUTTON_KEYS, pick)
                .hover_colors(HoverColors::default().text(color, FOREGROUND()))
                .focus_ring(Some(&stop.focus))
                .inset()
                .ring_color(RING())
                .into_any_element()
        })
        .collect();
    div()
        .debug_selector(|| "html-panel-tabs".into())
        .relative()
        .flex_none()
        .h(px(37.))
        .flex()
        .items_center()
        .gap_1()
        .px(px(if alone { 8. } else { 16. }))
        // At the window's top, they end where the window's buttons begin, and begin past those of macOS.
        .when(controls, |b| b.pr(px(window_controls::WIDTH + 8.)))
        .when(lights, |b| b.pl(px(traffic_lights::ROOM)))
        .border_b_1()
        .border_color(border())
        .when(controls || lights, |b| {
            b.child(window_controls::drags(div().absolute().inset_0(), "html-drag"))
        })
        .when(alone, |b| {
            let back = window_controls::holds(tool(
                "html-back-to-session",
                "arrow-left",
                (32., 16., RADIUS_LG),
                i18n::text("files-back-to-session"),
                false,
                true,
            ));
            b.child(button(root, back, "html-back-to-session", cx, |root, _, cx| {
                root.close_panel(cx)
            }))
        })
        .child(
            window_controls::holds(div().id("html-panel-tab-list"))
                .min_w_0()
                .flex()
                .items_center()
                .gap_1()
                .scroll_across()
                .track_scroll(&root.html.tabs_scroll)
                .children(list),
        )
        .child(div().flex_1())
        .when(!alone, |b| {
            let (id, name, title) = if root.html.full {
                ("html-panel-beside", "minimize", i18n::text("browser-put-beside"))
            } else {
                ("html-panel-full", "maximize", i18n::text("browser-widen"))
            };
            let full = tool(id, name, (32., 16., RADIUS_LG), title, false, true);
            let close = tool(
                "html-panel-close",
                "x",
                (32., 16., RADIUS_LG),
                i18n::text("common-close-esc"),
                false,
                true,
            )
            .mr(px(-8.));
            b.child(button(root, full, id, cx, |root, _, cx| root.toggle_html_full(cx)))
                .child(button(root, close, "html-panel-close", cx, |root, _, cx| {
                    root.close_panel(cx)
                }))
        })
}

fn bar(root: &Root, key: &Key, card: &Card, alone: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let small = (28., 15., RADIUS_MD);
    let (read, turned) = (key.clone(), key.clone());
    div()
        .debug_selector(|| "html-panel-bar".into())
        .flex_none()
        .h(px(48.))
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(if alone { 6. } else { 12. }))
        .border_b_1()
        .border_color(border())
        .child(button(
            root,
            tool(
                "html-reload",
                "refresh-cw",
                small,
                i18n::text("common-reload"),
                false,
                true,
            ),
            "html-reload",
            cx,
            move |root, _, cx| root.with_html(cx, |cards| cards.reload(&read)),
        ))
        .child(
            div()
                .debug_selector(|| "html-panel-path".into())
                .flex_1()
                .min_w_0()
                .h(px(32.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap_2()
                .rounded_full()
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .text_size(px(13.))
                .child(icon("file-code", 14., MUTED_FG()))
                .child(div().min_w_0().truncate().child(mono_text(card.path().to_owned()))),
        )
        .children(theme_button(card).map(|(mark, title)| {
            button(
                root,
                tool("html-panel-theme", mark, small, title, false, true),
                "html-panel-theme",
                cx,
                move |root, _, cx| root.with_html(cx, |cards| cards.turn_theme(&turned)),
            )
        }))
}

/// The page; or why there is none, over its place.
fn body(
    root: &Root,
    key: &Key,
    card: &Card,
    (offline, area): (Option<&str>, Option<Bounds<Pixels>>),
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let why = match &card.view {
        View::Failed { error, offline: true } => Some((offline.map_or_else(|| error.clone(), offline_says), false)),
        View::Failed { error, .. } => Some((error.clone(), true)),
        View::Waiting => offline.map(|name| (offline_says(name), false)),
        _ => card.page_error().map(|error| (error.to_owned(), true)),
    };
    let over = why.map(|(why, again)| {
        let title = i18n::text_with("html-not-opened", [("path", card.path().into())]);
        let again = again.then(|| {
            let button = bordered("html-panel-again".into(), i18n::text("html-open-again"));
            let does = act_on(key, cx, |root, key, _, cx| {
                root.with_html(cx, |cards| cards.reload(key))
            });
            match stop(root, "html-panel-again", cx) {
                Some(stop) => (stop.presses(button, BUTTON_KEYS, does))
                    .focus_ring(Some(&stop.focus))
                    .ring_color(RING())
                    .into_any_element(),
                None => button.into_any_element(),
            }
        });
        div()
            .debug_selector(|| "html-panel-trouble".into())
            .absolute()
            .inset_0()
            .p_4()
            .bg(BACKGROUND())
            .child(trouble(title, &why, again))
    });
    let select = area
        .filter(|_| over.is_none())
        .and_then(|area| select_of(card, area, Place::Panel, area.origin, cx));
    let shown = Shown {
        place: Place::Panel,
        corners: 0.,
        mask: None,
    };
    let (down, up) = (key.clone(), key.clone());
    div()
        .id("html-panel-page")
        .debug_selector(|| "html-panel-page".into())
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(ground(card))
        .track_focus(&card.focus)
        .on_key_down(cx.listener(move |root, event, window, cx| root.html_key_down(&down, event, window, cx)))
        .on_key_up(cx.listener(move |root, event, _, cx| root.html_key_up(&up, event, cx)))
        .child(surface(root, key, card, shown, cx))
        .children(select)
        .children(over)
}
