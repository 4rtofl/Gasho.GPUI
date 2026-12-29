// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A card in the conversation: its bar, the place of its page, and what is under it. What is pressed is all here, for the
//! keys to go through it in the conversation's order; the page itself is drawn over its place ([`super::page`]).

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use gasho_gpui::html::source;
use gasho_gpui::i18n;
use gasho_gpui::state::ReplyHtml;
use gpui::{
    AnyElement, BoxShadow, Context, Div, FontWeight, SharedString, Stateful, Window, canvas, div, hsla, prelude::*, px,
    relative,
};

use super::super::anim::{self, HoverColors, HoverColorsExt, Hovered, Slots, mix_oklab};
use super::super::conversation_pick::Path;
use super::super::detail::place;
use super::super::focus_ring::FocusRingExt;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::markdown_view::{Md, Reply};
use super::super::reply_visuals::{action, came_from, tile_ring, tile_shadow};
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stop};
use super::super::theme::*;
use super::super::touch::ScrollsAcross as _;
use super::super::{Detail, Root, tab_stops, tooltip};
use super::cards::{Card, Key, Laid, Text, View};
use super::page::{act_on, keys};

/// The height of the bar over the page.
pub(super) const BAR: f32 = 44.;
/// The height of the shade at the foot of a page cut short.
pub(super) const SHADE: f32 = 96.;
/// The most the source shown is high, and how high its rows are.
const SOURCE: f32 = 320.;
const SOURCE_ROW: f32 = 20.;

/// What is said of a page with no working server to have it from.
pub(super) fn offline_says(name: &str) -> String {
    i18n::text_with("html-offline", [("server", name.into())])
}

/// What the theme's button does, and its mark: of the theme it turns to.
pub(super) fn theme_button(card: &Card) -> Option<(&'static str, Cow<'static, str>)> {
    let mark = match card.theme {
        gasho_gpui::html::Theme::Dark => "sun",
        gasho_gpui::html::Theme::Light => "moon",
    };
    (card.page().is_some_and(|page| page.themed)).then(|| (mark, i18n::text("html-turn-theme")))
}

/// The ground of the page until its frame is there: its own, as far as it is known.
pub(super) fn ground(card: &Card) -> gpui::Rgba {
    let themed = card.page().is_some_and(|page| page.themed);
    rgb(if themed && card.theme == gasho_gpui::html::Theme::Dark {
        0x0f1115
    } else {
        0xffffff
    })
}

/// Whether the card ends with its page: nothing is under it on its tile.
pub(super) fn ends_with_page(card: &Card) -> bool {
    !(card.is_tall() && card.open) && card.blocked().and_then(|blocked| blocked.says()).is_none()
}

/// The shadow and the line around the way to the rest of the page.
pub(super) fn pill_shadow() -> Vec<BoxShadow> {
    with_ring(
        vec![css_shadow(0., 8., 20., 0., shadow(hsla(0., 0., 0., 0.4)))],
        1.,
        border_hover(),
    )
}

pub(super) fn pill(label: impl IntoElement, mark: &'static str) -> Div {
    div()
        .flex_none()
        .h(px(34.))
        .pl(px(14.))
        .pr(px(12.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded_full()
        .bg(HIGHLIGHT())
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(FOREGROUND())
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
        .child(icon(mark, 14., FOREGROUND()))
}

/// `pill` in the middle, at the foot of the page.
pub(super) fn at_foot(pill: impl IntoElement) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(14.))
        .flex()
        .justify_center()
        .child(pill)
}

/// A button with a border, as 「もう一度開く」 and 「ここに戻す」 are.
pub(super) fn bordered(id: SharedString, label: impl IntoElement) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .flex_none()
        .h(px(32.))
        .px(px(12.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(HIGHLIGHT())
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(FOREGROUND())
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
        .hover_now(|b| b.border_color(border_hover()))
}

/// What a page says in its place, on amber: why it is not there.
pub(super) fn trouble(title: String, why: &str, again: Option<AnyElement>) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .items_start()
        .p(px(14.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(alpha(AMBER, 0x4d))
        .bg(alpha(AMBER, 0x0f))
        .text_size(px(12.5))
        .line_height(relative(1.5))
        .text_color(MUTED_FG())
        .child(
            div()
                .flex()
                .max_w_full()
                .items_start()
                .gap(px(6.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(AMBER_300))
                .child(icon("triangle-alert", 14., rgb(AMBER_300)).mt(px(2.5)))
                .child(div().min_w_0().child(title)),
        )
        .child(div().mt(px(6.)).max_w_full().child(why.to_owned()))
        .children(again.map(|again| div().mt(px(12.)).child(again)))
}

/// Where the card is drawn.
struct At<'a> {
    key: &'a Key,
    detail: &'a Detail,
    layer: Option<&'a Slots>,
    cx: &'a Context<'a, Root>,
}

impl At<'_> {
    fn stop(&self, part: &str) -> Stop {
        self.detail.stops.stop(self.key.id(part), self.cx)
    }

    /// The control `part` doing `f` with the card.
    fn does<E: gpui::StatefulInteractiveElement>(
        &self,
        control: E,
        part: &str,
        f: impl Fn(&mut Root, &Key, &mut Window, &mut Context<Root>) + 'static,
    ) -> (E, Stop) {
        let stop = self.stop(part);
        let control = stop.presses(control, BUTTON_KEYS, act_on(self.key, self.cx, f));
        (control, stop)
    }
}

/// The card of `html`, of the entry `entry`, in the reply; none, where it is drawn already.
pub(in crate::ui) fn in_reply(
    key: &str,
    entry: u64,
    html: &ReplyHtml,
    (md, reply): (&Md, &Reply),
    path: &Path,
) -> Option<AnyElement> {
    let id = Key {
        entry,
        ticket: html.ticket.clone(),
    };
    let mut cards = reply.detail.html.borrow_mut();
    let beside = cards.side() == Some(&id);
    let offline = cards.offline().map(offline_says);
    let card = cards.draw(&id, html, reply.cx)?;
    let at = At {
        key: &id,
        detail: reply.detail,
        layer: md.layer,
        cx: reply.cx,
    };
    let whole = div().debug_selector(|| "html-card".into()).min_w_0().flex().flex_col();
    let not_open = match &card.view {
        View::Failed { offline: true, error } => Some((offline.unwrap_or_else(|| error.clone()), false)),
        View::Failed { error, .. } => Some((error.clone(), true)),
        View::Waiting if !beside => offline.map(|why| (why, false)),
        _ => None,
    };
    let is_open = not_open.is_none();
    if let Some((why, again)) = not_open.filter(|_| !beside) {
        let title = i18n::text_with("html-not-opened", [("path", card.path().into())]);
        let said = trouble(title, &why, again.then(|| again_button(&at)));
        // It is measured all the same: what is seen of it is what opens it again.
        let laid = said.relative().child(measured(&at, card));
        return Some(
            whole
                .child(laid.debug_selector(|| "html-trouble".into()))
                .into_any_element(),
        );
    }
    let tile = div()
        .debug_selector(|| "html-tile".into())
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .shadow(tile_shadow());
    // Only the bar and the page are in the panel.
    let tile = if beside {
        tile.child(gone(&at))
    } else {
        tile.child(bar(&at, card))
            .child(page(&at, card))
            .children((card.is_tall() && card.open && card.page_error().is_none()).then(|| fold(&at)))
    };
    if !is_open {
        return Some(whole.child(tile).into_any_element());
    }
    let copied = md.copied == Some(id.id("copy").as_ref());
    let under = div()
        .debug_selector(|| "html-under".into())
        .mt(px(6.))
        .px(px(4.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .text_size(px(11.5))
        .text_color(MUTED_FG())
        .child(came_from(key, card.path(), md, path))
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .child(action(
                    (id.id("source").to_string(), "html-show-source"),
                    ("code", None),
                    i18n::text(if card.source_open {
                        "html-hide-source"
                    } else {
                        "html-show-source"
                    })
                    .into(),
                    reply,
                    {
                        let id = id.clone();
                        move |root, _, cx| root.with_html(cx, |cards| cards.toggle_source(&id))
                    },
                ))
                .child(action(
                    (id.id("copy").to_string(), "html-copy"),
                    if copied {
                        ("check", Some(rgb(EMERALD).into()))
                    } else {
                        ("copy", None)
                    },
                    i18n::text(if copied { "conversation-copied" } else { "html-copy" }).into(),
                    reply,
                    {
                        let id = id.clone();
                        move |root, _, cx| root.copy_html(&id, cx)
                    },
                )),
        );
    let whole = whole
        .child(tile.children(kept_from(&at, card)))
        .child(under)
        .children(card.source_open.then(|| source_shown(&at, card)));
    Some(whole.into_any_element())
}

/// 「もう一度開く」.
fn again_button(at: &At) -> AnyElement {
    let (button, stop) = at.does(
        bordered(at.key.id("again"), i18n::text("html-open-again")).debug_selector(|| "html-again".into()),
        "again",
        |root, key, window, cx| {
            root.with_html(cx, |cards| cards.reload(key));
            root.focus_in_html(key, "page", window, cx);
        },
    );
    button
        .focus_ring(Some(&stop.focus))
        .ring_color(RING())
        .into_any_element()
}

/// The card while its page is in the panel beside the conversation.
fn gone(at: &At) -> impl IntoElement + use<> {
    let (back, stop) = at.does(
        bordered(at.key.id("back"), i18n::text("html-put-back")).debug_selector(|| "html-back".into()),
        "back",
        |root, key, window, cx| {
            root.close_panel(cx);
            root.focus_in_html(key, "side", window, cx);
        },
    );
    div()
        .debug_selector(|| "html-beside".into())
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(14.))
        .pr(px(14.))
        .pl(px(18.))
        .text_size(px(13.))
        .text_color(MUTED_FG())
        .child(div().flex_1().min_w_0().child(i18n::text("html-beside")))
        .child(back.focus_ring(Some(&stop.focus)).ring_color(RING()))
}

/// The bar over the page: its title, or the tabs of the pages, the theme, and the way to the panel.
fn bar(at: &At, card: &Card) -> impl IntoElement + use<> {
    let pages = card.pages();
    let shown = card.page_id().unwrap_or_default();
    let tabs = pages.iter().map(|(id, title)| {
        let part = format!("tab-{id}");
        let on = id == shown;
        let color = if on { FOREGROUND() } else { MUTED_FG() };
        let (picked, seen) = (id.clone(), format!("html-tab-{id}"));
        let tab = div()
            .id(at.key.id(&part))
            .debug_selector(move || seen)
            .relative()
            .flex_none()
            .max_w(px(280.))
            .h_full()
            .px(px(10.))
            .flex()
            .items_center()
            .cursor_pointer();
        let (tab, stop) = at.does(tab, &part, move |root, key, _, cx| {
            root.with_html(cx, |cards| cards.pick_page(key, &picked));
        });
        tab.text_color(color)
            .hover_colors(HoverColors::default().text(color, FOREGROUND()))
            .child(div().min_w_0().truncate().child(title.clone()))
            .when(on, |b| {
                b.child(
                    div()
                        .debug_selector(|| "html-tab-on".into())
                        .absolute()
                        .left(px(10.))
                        .right(px(10.))
                        .bottom_0()
                        .h(px(2.))
                        .bg(FOREGROUND()),
                )
            })
            .focus_ring(Some(&stop.focus))
            .inset()
            .ring_color(RING())
            .into_any_element()
    });
    let heading = if pages.len() > 1 {
        div()
            .id(at.key.id("tabs"))
            .debug_selector(|| "html-tabs".into())
            .min_w_0()
            .h_full()
            .flex()
            .scroll_across()
            .children(tabs)
            .into_any_element()
    } else {
        let title = pages.first().map(|(_, title)| title.clone()).unwrap_or_default();
        div()
            .debug_selector(|| "html-title".into())
            .min_w_0()
            .px(px(10.))
            .flex()
            .items_center()
            .gap_2()
            .text_color(FOREGROUND())
            .child(icon("file-code", 14., MUTED_FG()))
            .child(div().min_w_0().truncate().child(title))
            .into_any_element()
    };
    let button = |part: &'static str, mark: &'static str, title: Cow<'static, str>, seen: &'static str| {
        div()
            .id(at.key.id(part))
            .debug_selector(move || seen.into())
            .flex_none()
            .size(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .tooltip(tooltip::text(title))
            .hover_along(move |b, along| {
                let ground = mix_oklab(alpha(SURFACE_HOVER(), 0).into(), SURFACE_HOVER().into(), along);
                let color = mix_oklab(MUTED_FG().into(), FOREGROUND().into(), along);
                b.bg(ground).child(icon(mark, 15., color))
            })
    };
    let theme = theme_button(card).map(|(mark, title)| {
        let (button, stop) = at.does(
            button("theme", mark, title, "html-theme"),
            "theme",
            |root, key, _, cx| root.with_html(cx, |cards| cards.turn_theme(key)),
        );
        button.focus_ring(Some(&stop.focus)).ring_color(RING())
    });
    let (side, stop) = at.does(
        button("side", "panel-right", i18n::text("html-open-beside"), "html-side"),
        "side",
        |root, key, _, cx| root.open_html_beside(key, cx),
    );
    div()
        .debug_selector(|| "html-bar".into())
        .flex_none()
        .h(px(BAR))
        .pl(px(8.))
        .pr(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .gap_1()
        .border_b_1()
        .border_color(border())
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(heading)
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(2.))
                .children(theme)
                .child(side.focus_ring(Some(&stop.focus)).ring_color(RING())),
        )
}

/// Tells where the page goes, in the element it is in.
fn measured(at: &At, card: &Card) -> impl IntoElement + use<> {
    let cards = at.detail.html.clone();
    let (laid, painted) = (cards.clone(), cards);
    let (key, root) = (at.key.clone(), at.cx.entity());
    let name = format!("html-page-{}", card.html.ticket);
    let spot = canvas(
        move |bounds, window, _| {
            let mask = window.content_mask().bounds;
            laid.borrow_mut().lay(&key, Laid { bounds, mask });
        },
        move |_, (), window, cx| {
            if painted.borrow_mut().paint(window.content_mask().bounds) {
                cx.defer(move |cx| root.update(cx, |root, cx| root.html_changed(cx)));
            }
        },
    );
    div()
        .debug_selector(move || name)
        .absolute()
        .inset_0()
        .child(spot.size_full())
}

/// The place of the page, as high as the card shows it: a box that pulses until its first frame is there.
fn page(at: &At, card: &Card) -> AnyElement {
    if let Some(why) = card.page_error() {
        let title = i18n::text_with("html-page-not-opened", [("path", card.path().into())]);
        return div()
            .relative()
            .p(px(14.))
            .child(trouble(title, why, Some(again_button(at))).debug_selector(|| "html-page-trouble".into()))
            .child(measured(at, card))
            .into_any_element();
    }
    let ends = ends_with_page(card);
    let pulsing = (!card.measured()).then(|| {
        let pulse = anim::pulse(at.key.id("pulsing"), 1., || {
            div().w_full().h_full().rounded(px(RADIUS_LG)).bg(SURFACE_HOVER())
        })
        .reduced_to(0.);
        div()
            .debug_selector(|| "html-pulse".into())
            .absolute()
            .inset(px(16.))
            .flex()
            .flex_col()
            .child(place(pulse, at.layer))
    });
    let stop = at.stop("page");
    // Enter goes into the page. The mouse is taken over it ([`super::page::surface`]), not here: a press of a button
    // over the page would come here too.
    let enter = tab_stops::on_keys(
        stop.drawn(div().id(at.key.id("page")))
            .debug_selector(|| "html-page-stop".into())
            .absolute()
            .inset_0()
            .track_focus(&stop.focus),
        LINK_KEYS,
        act_on(at.key, at.cx, |root, key, window, cx| root.enter_html(key, window, cx)),
    );
    let rest = (card.is_tall() && !card.open).then(|| {
        let (rest, _) = at.does(
            pill(i18n::text("html-show-rest"), "chevron-down")
                .id(at.key.id("rest"))
                .debug_selector(|| "html-rest".into()),
            "rest",
            |root, key, _, cx| root.toggle_html(key, cx),
        );
        at_foot(rest)
    });
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(px(card.shown_height()))
        .overflow_hidden()
        .when(ends, |b| b.rounded_b(px(RADIUS_2XL)))
        .when(card.measured(), |b| b.bg(ground(card)))
        .children(pulsing)
        .child(measured(at, card))
        .child(enter)
        .child(keys(at.key, &card.focus, at.cx))
        .children(rest)
        .into_any_element()
}

/// 「たたむ」, under all of the page: the keys come to it as to 「続きを見る」, whose place it takes, for them to stay as
/// one is pressed.
fn fold(at: &At) -> impl IntoElement + use<> {
    let (fold, stop) = at.does(
        pill(i18n::text("html-fold"), "chevron-up")
            .id(at.key.id("fold"))
            .debug_selector(|| "html-fold".into())
            .shadow(with_ring(Vec::new(), 1., border()))
            .hover_now(|b| b.bg(SURFACE_HOVER())),
        "rest",
        |root, key, _, cx| root.toggle_html(key, cx),
    );
    div()
        .flex()
        .justify_center()
        .p(px(10.))
        .border_t_1()
        .border_color(border())
        .child(fold.focus_ring(Some(&stop.focus)).ring_color(RING()))
}

/// How many addresses the page was kept from, and which once it is pressed: text, none of them a link.
fn kept_from(at: &At, card: &Card) -> Option<impl IntoElement + use<>> {
    let blocked = card.blocked()?;
    let says = blocked.says()?;
    let open = card.blocked_open;
    let line = div()
        .id(at.key.id("blocked"))
        .debug_selector(|| "html-blocked".into())
        .min_h(px(40.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(7.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(AMBER_300))
        .cursor_pointer();
    let (line, stop) = at.does(line, "blocked", |root, key, _, cx| {
        root.with_html(cx, |cards| {
            if let Some(card) = cards.change(key) {
                card.blocked_open = !card.blocked_open;
            }
        });
    });
    let line = line
        .child(icon("triangle-alert", 14., rgb(AMBER_300)))
        .child(div().flex_1().min_w_0().child(says))
        .child(icon(if open { "chevron-up" } else { "chevron-down" }, 14., MUTED_FG()));
    let list = open.then(|| {
        let more = (blocked.count as usize).saturating_sub(blocked.targets.len());
        div()
            .debug_selector(|| "html-blocked-list".into())
            .pl(px(37.))
            .pr(px(16.))
            .pb(px(14.))
            .text_color(MUTED_FG())
            .child(i18n::text("html-blocked-note"))
            .children(blocked.targets.iter().map(|target| {
                div()
                    .debug_selector(|| "html-blocked-target".into())
                    .min_w_0()
                    .font_family(MONO)
                    .text_size(px(11.5))
                    .line_height(relative(1.7))
                    .text_color(NEUTRAL_300())
                    .child(mono_text(source::shown(&target.url)))
            }))
            .when(more > 0 && !blocked.targets.is_empty(), |b| {
                b.child(i18n::text_with("html-blocked-more", [("count", more.into())]))
            })
    });
    Some(
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(border())
            .text_size(px(12.5))
            .child(line.focus_ring(Some(&stop.focus)).inset().ring_color(RING()))
            .children(list),
    )
}

/// The rows `rows` of the source.
fn source_rows(text: &Text, rows: Range<usize>) -> Vec<AnyElement> {
    let rows = rows.start.min(text.rows.len())..rows.end.min(text.rows.len());
    (text.rows[rows].iter())
        .map(|row| {
            div()
                .h(px(SOURCE_ROW))
                .whitespace_nowrap()
                .child(mono_text(source::shown(&text.text[row.clone()])))
                .into_any_element()
        })
        .collect()
}

/// The source of the page shown, as it is written: only the rows in view are drawn.
fn source_shown(at: &At, card: &Card) -> impl IntoElement + use<> {
    let said = |text: String| {
        div()
            .px(px(14.))
            .pb(px(14.))
            .text_size(px(12.5))
            .text_color(MUTED_FG())
            .child(text)
            .into_any_element()
    };
    let body = match (card.source(), &card.source_error) {
        (Some(text), _) => {
            let widest = text.widest;
            let drawn: Rc<Text> = text.clone();
            div()
                .id(at.key.id("source-text"))
                .debug_selector(|| "html-source-text".into())
                .max_h(px(SOURCE))
                .px(px(14.))
                .pt(px(2.))
                .pb(px(14.))
                .font_family(MONO)
                .text_size(px(12.5))
                .line_height(px(SOURCE_ROW))
                .text_color(NEUTRAL_300())
                .overflow_scroll()
                .track_scroll(&card.source_scroll)
                .child(
                    lazy_rows(text.rows.len(), move |rows, _, _| source_rows(&drawn, rows))
                        .width_from(move |_, _| widest),
                )
                .scrollbars()
                .handle(&card.source_scroll)
                .into_any_element()
        }
        (None, Some(error)) => said(error.clone()),
        (None, None) => said(i18n::text("html-source-loading").into()),
    };
    div()
        .debug_selector(|| "html-source".into())
        .mt(px(8.))
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .bg(HIGHLIGHT())
        .shadow(with_ring(Vec::new(), 1., border()))
        .child(
            div()
                .flex_none()
                .h(px(36.))
                .px(px(14.))
                .flex()
                .items_center()
                .font_family(MONO)
                .text_size(px(11.))
                .text_color(MUTED_FG())
                .child(mono_text("html")),
        )
        .child(body)
}

/// HTML being made, `named` as the agent's call names it: a box pulsing as the card will be.
pub(in crate::ui) fn making(key: &str, named: Option<&str>, layer: Option<&Slots>) -> AnyElement {
    let label = match named {
        Some(name) => i18n::text_with("html-being-made-named", [("name", name.into())]),
        None => i18n::text("html-being-made").into(),
    };
    let turning = anim::spinner(
        SharedString::from(format!("{key}-html-turning")),
        "loader-circle",
        14.,
        MUTED_FG(),
    )
    .reduced_to(0.);
    let pulsing = anim::pulse(SharedString::from(format!("{key}-html-pulsing")), 1., || {
        div().w_full().h(px(200.)).rounded(px(RADIUS_LG)).bg(SURFACE_HOVER())
    })
    .reduced_to(0.);
    div()
        .debug_selector(|| "html-making".into())
        .min_w_0()
        .flex()
        .flex_col()
        .p(px(16.))
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .shadow(tile_ring())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(MUTED_FG())
                .child(place(turning, layer))
                .child(div().min_w_0().truncate().child(label)),
        )
        .child(div().mt(px(12.)).flex().flex_col().child(place(pulsing, layer)))
        .into_any_element()
}
