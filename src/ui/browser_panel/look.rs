// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How the panel of the IntegratedBrowser looks: the tabs, the bar with the address, and under them the page, or what
//! is said and offered while there is none.

use std::borrow::Cow;

use gasho_gpui::browser::{History, PageErrorKind, PageWidth, Port, Status, Tab, address};
use gasho_gpui::file_text::format_bytes;
use gasho_gpui::i18n;
use gasho_gpui::motion::{Tween, ease};
use gasho_gpui::state::agent_speaker;
use gpui::{
    AnimationExt, AnyElement, Context, Div, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, relative,
};

use super::super::anchored_list::{AnchoredList, Side};
use super::super::anim::{GroupHoverExt, HoverColors, HoverColorsExt, Hovered, Slots};
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::touch::{ScrollsAcross as _, ScrollsDown as _};
use super::super::{Root, tooltip, traffic_lights, window_controls};
use super::{BarMenu, Host, Open, View, agent, bubble, console, page, select, stack};

/// The width of 「その他」 and, at the least, of the pages offered under the address.
const MENU: f32 = 264.;
/// The width of the panel under which its bar shows no name of a button.
const NARROW: f32 = 500.;

/// What is under the bars.
pub(super) enum Body<'a> {
    Page,
    NewTab,
    /// A line alone: what is waited for, or why there is no browser now.
    Said(SharedString),
    /// The page, or the browser, is not there: why, and what can be done.
    Trouble(Trouble<'a>),
}

pub(super) struct Trouble<'a> {
    icon: &'static str,
    pub(super) title: SharedString,
    text: SharedString,
    act: Act<'a>,
}

pub(super) enum Act<'a> {
    None,
    /// Chromium is fetched, once asked to.
    Install,
    Restart,
    /// The page is read again; or another port listened on is opened.
    Again(&'a [Port]),
}

pub(super) fn body(root: &Root) -> Body<'_> {
    if let Some(why) = root.browser_unavailable() {
        return Body::Said(why.into());
    }
    let restart = |text: String| {
        Body::Trouble(Trouble {
            icon: "globe",
            title: i18n::text("browser-not-opened").into(),
            text: text.into(),
            act: Act::Restart,
        })
    };
    let open = match &root.browser.view {
        View::Waiting | View::Opening { .. } => return Body::Said(i18n::text(STARTING).into()),
        View::Failed(why) => return restart(why.clone()),
        View::Open(open) => open,
    };
    let Some(state) = &open.state else {
        return Body::Said(i18n::text(STARTING).into());
    };
    match &state.status {
        Status::Starting => Body::Said(i18n::text(STARTING).into()),
        Status::Missing => Body::Trouble(Trouble {
            icon: "globe",
            title: i18n::text("browser-no-chromium").into(),
            text: match &state.error {
                Some(error) => error.clone().into(),
                None => i18n::text_with("browser-needs-chromium", [("server", root.browser_machine().into())]).into(),
            },
            act: Act::Install,
        }),
        Status::Installing => Body::Trouble(Trouble {
            icon: "globe",
            title: i18n::text("browser-fetching-chromium").into(),
            text: state.install.as_ref().map_or_else(SharedString::default, |install| {
                let received = format_bytes(install.received as u64);
                match install.total {
                    Some(total) => format!("{received} / {}", format_bytes(total as u64)).into(),
                    None => received.into(),
                }
            }),
            act: Act::None,
        }),
        Status::Failed => restart(state.error.clone().unwrap_or_default()),
        Status::Ready => match state.shown() {
            None => Body::NewTab,
            Some(tab) if tab.url.is_empty() && !tab.loading => Body::NewTab,
            Some(tab) => match &tab.error {
                None => Body::Page,
                Some(error) => Body::Trouble(Trouble {
                    icon: "plug",
                    title: i18n::text_with("browser-unreachable", [("place", address::parts(&tab.url).0.into())])
                        .into(),
                    text: match error.kind {
                        PageErrorKind::Refused if is_local(&tab.url) => {
                            i18n::text_with("browser-port-unused", [("server", root.browser_machine().into())]).into()
                        }
                        _ => error.text.clone().into(),
                    },
                    act: Act::Again(&open.ports.list),
                }),
            },
        },
    }
}

/// The width of the whole panel, with what it has beside the page.
pub(super) fn panel_width(root: &Root) -> f32 {
    root.dock_layout(root.room())
        .map_or(root.sidebar.window_width, |dock| dock.width)
}

/// What the bar has beside the address: its buttons, and the gaps.
fn beside_address(panel: f32, alone: bool) -> f32 {
    let split = if panel < NARROW { 63. } else { 159. };
    let edges = if alone { 6. + 2. } else { 12. + 6. };
    // Six buttons and the split one, each 2px from the next, and what is right of the split one.
    6. * 28. + split + 7. * 2. + 4. + edges * 2.
}

/// The text of a browser that is being opened.
const STARTING: &str = "browser-starting";

/// Whether the page is the working server's own.
fn is_local(url: &str) -> bool {
    let host = address::parts(url).0;
    let host = match host.rsplit_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok() => name,
        _ => &host,
    };
    host.ends_with("localhost") || host.starts_with("127.") || host == "[::1]"
}

/// The panel, `alone` in the conversation's place while the window is narrow.
pub(in crate::ui) fn render(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    if !root.browser_shown() {
        return div().into_any_element();
    }
    root.sync_browser_seen();
    root.sync_browser_focus(window, cx);
    let root = &*root;
    let alone = root.panel_alone();
    let layer = if alone {
        &root.parts.root_motion
    } else {
        &root.parts.dock_motion
    };
    let body = body(root);
    let shows_page = matches!(body, Body::Page);
    let over = match body {
        Body::Page => None,
        Body::NewTab => Some(new_tab(root, cx)),
        Body::Said(text) => Some(
            div()
                .debug_selector(|| "browser-said".into())
                .px_4()
                .py(px(24.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(text)
                .into_any_element(),
        ),
        Body::Trouble(trouble) => Some(render_trouble(trouble, cx)),
    };
    let comments = &root.browser.comments;
    let page = div()
        .id("browser-body")
        .debug_selector(|| "browser-body".into())
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .track_focus(&root.browser.focus)
        .on_key_down(cx.listener(Root::page_key_down))
        .on_key_up(cx.listener(|root, event, _, cx| root.page_key_up(event, cx)))
        .child(page::render(root, shows_page, cx))
        .children(agent::edge(root))
        .children(shows_page.then(|| bubble::render(root, cx)).flatten())
        .children(shows_page.then(|| page_select(root, cx)).flatten())
        .children(shows_page.then(|| agent::cursor(root, window, cx)).flatten())
        .children(over.map(|over| {
            div().absolute().inset_0().flex().flex_col().child(
                div()
                    .id("browser-over")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .track_scroll(&root.browser.list_scroll)
                    .child(over)
                    .scrollbars()
                    .handle(&root.browser.list_scroll),
            )
        }));
    div()
        .debug_selector(|| "browser-panel".into())
        .track_focus(&root.browser.panel)
        .size_full()
        .flex()
        .flex_col()
        .child(tabs(root, alone, layer, cx))
        .child(bar(root, alone, cx))
        .children(agent::band(root, layer, cx))
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(page)
                        .children((shows_page && root.browser.console.shown).then(|| console::render(root, cx))),
                )
                .children(comments.shown.then(|| stack::render(root, stack::lies_over(root), cx))),
        )
        .into_any_element()
}

/// The list open of a `<select>` of the page.
fn page_select(root: &Root, cx: &Context<Root>) -> Option<AnyElement> {
    let menu = root.browser.open()?.select.as_ref()?;
    let (area, _) = root.browser.area?;
    let mut place = page::bounds_of(root.browser_space()?.rect_to_window(menu.list.rect));
    place.origin -= area.origin;
    Some(select::render(menu, Host::Browser, place, cx))
}

/// A button of an icon, `size` across, `lit` while what it opens is open. Without a `title`, it says nothing of itself.
pub(in crate::ui) fn tool(
    id: &'static str,
    name: &'static str,
    (size, icon_size, radius): (f32, f32, f32),
    title: impl Into<SharedString>,
    lit: bool,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
    let title = title.into();
    let color = if lit { FOREGROUND() } else { MUTED_FG() };
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .when(lit, |b| b.bg(SURFACE_RAISED()))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.4))
        .when(!title.is_empty(), |b| b.tooltip(tooltip::text(title)))
        .hover_group(id)
        .hover_now(move |b| if enabled { b.bg(SURFACE_RAISED()) } else { b })
        .child(icon(name, icon_size, color).group_hover_now(id, move |icon| {
            if enabled { icon.text_color(FOREGROUND()) } else { icon }
        }))
}

/// The button of the session's header that opens the browser, and closes it (`open`). While it is closed and the
/// session's agent, `acting`, operates it, it has the agent's mark.
pub(in crate::ui) fn header_button(open: bool, acting: Option<&str>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let acting = acting.filter(|_| !open);
    let title = match acting {
        _ if open => i18n::text("browser-close"),
        None => i18n::text("browser-open"),
        Some(agent) => i18n::text_with("browser-open-acting", [("agent", agent_speaker(agent).into())]).into(),
    };
    tool("header-browser", "globe", (28., 14., RADIUS_MD), title, open, true)
        .relative()
        .children(acting.map(agent::header_mark))
        .on_click(cx.listener(|root, _, _, cx| root.toggle_browser(cx)))
}

fn tabs(root: &Root, alone: bool, layer: &Slots, cx: &Context<Root>) -> impl IntoElement + use<> {
    let state = root.browser.open().and_then(|open| open.state.as_ref());
    let ready = state.is_some_and(|state| state.status == Status::Ready);
    let shown = state.and_then(|state| state.tab.clone());
    let list: Vec<_> = (state.into_iter().flat_map(|state| &state.tabs))
        .map(|tab| render_tab(root, tab, shown.as_deref() == Some(tab.id.as_str()), layer, cx))
        .collect();
    // Beside the conversation, the panel is under the window's buttons on Windows, and right of those of macOS.
    let controls = alone && window_controls::shown();
    let lights = alone && traffic_lights::over_window();
    let full = root.browser.full;
    div()
        .debug_selector(|| "browser-tabs".into())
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
            b.child(window_controls::drags(div().absolute().inset_0(), "browser-drag"))
        })
        .when(alone, |b| {
            b.child(
                window_controls::holds(tool(
                    "browser-back-to-session",
                    "arrow-left",
                    (32., 16., RADIUS_LG),
                    i18n::text("files-back-to-session"),
                    false,
                    true,
                ))
                .on_click(cx.listener(|root, _, _, cx| root.close_panel(cx))),
            )
        })
        .child(
            window_controls::holds(div().id("browser-tab-list"))
                .min_w_0()
                .flex()
                .items_center()
                .gap_1()
                .scroll_across()
                .track_scroll(&root.browser.tabs_scroll)
                .children(list),
        )
        .when(ready, |b| {
            b.child(
                window_controls::holds(tool(
                    "browser-tab-add",
                    "plus",
                    (28., 16., RADIUS_MD),
                    i18n::text("browser-new-tab"),
                    false,
                    true,
                ))
                .on_click(cx.listener(|root, _, window, cx| root.add_browser_tab(None, window, cx))),
            )
        })
        .child(div().flex_1())
        .when(!alone, |b| {
            let (id, name, title) = if full {
                ("browser-beside", "minimize", i18n::text("browser-put-beside"))
            } else {
                ("browser-full", "maximize", i18n::text("browser-widen"))
            };
            b.child(
                tool(id, name, (32., 16., RADIUS_LG), title, false, true)
                    .on_click(cx.listener(|root, _, _, cx| root.toggle_browser_full(cx))),
            )
            .child(
                tool(
                    "browser-close",
                    "x",
                    (32., 16., RADIUS_LG),
                    i18n::text("common-close-esc"),
                    false,
                    true,
                )
                .mr(px(-8.))
                .on_click(cx.listener(|root, _, _, cx| root.close_panel(cx))),
            )
        })
}

fn render_tab(root: &Root, tab: &Tab, active: bool, layer: &Slots, cx: &Context<Root>) -> impl IntoElement + use<> {
    let operated = agent::tab_mark(root, &tab.id);
    // The agent's tab is not closed under it.
    let closes = operated.is_none();
    let empty = tab.url.is_empty();
    let name: SharedString = if !tab.title.is_empty() {
        tab.title.clone().into()
    } else if empty {
        i18n::text("browser-new-tab").into()
    } else {
        address::parts(&tab.url).0.into()
    };
    let color = if active { FOREGROUND() } else { MUTED_FG() };
    let (select, close) = (tab.id.clone(), tab.id.clone());
    let (id, close_id) = (
        SharedString::from(format!("browser-tab-{}", tab.id)),
        SharedString::from(format!("browser-tab-close-{}", tab.id)),
    );
    let mark = if tab.loading {
        spinning(
            SharedString::from(format!("browser-tab-loading-{}", tab.id)),
            "loader-circle",
            14.,
            color,
            1.,
            layer,
        )
    } else {
        operated.unwrap_or_else(|| icon(if empty { "plus" } else { "globe" }, 14., MUTED_FG()).into_any_element())
    };
    let (seen, close_seen) = (id.clone(), close_id.clone());
    div()
        .id(id)
        .debug_selector(move || seen.to_string())
        .relative()
        .flex_none()
        .h(px(36.))
        .max_w(px(224.))
        .flex()
        .items_center()
        .gap_2()
        .pl(px(10.))
        .pr(px(6.))
        .tw_text_xs()
        .text_color(color)
        .cursor_pointer()
        .tooltip(tooltip::text(name.clone()))
        .hover_colors(HoverColors::default().text(color, FOREGROUND()))
        .on_click(cx.listener(move |root, _, _, cx| {
            if !active {
                root.select_browser_tab(select.clone(), cx);
            }
        }))
        .child(mark)
        .child(div().min_w_0().truncate().child(name))
        .child(
            div()
                .id(close_id)
                .debug_selector(move || close_seen.to_string())
                .flex_none()
                .ml(px(-4.))
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .when(closes, |b| {
                    b.cursor_pointer()
                        .tooltip(tooltip::text(i18n::text("browser-close-tab")))
                })
                .child(icon("x", 12., FOREGROUND()))
                .on_click(cx.listener(move |root, _, _, cx| {
                    cx.stop_propagation();
                    root.close_browser_tab(close.clone(), cx);
                }))
                // `opacity-60 transition hover:bg-white/15 hover:opacity-100`.
                .hover_along(move |b, along| {
                    if closes {
                        b.opacity(0.6 + 0.4 * along)
                            .bg(gpui::Hsla::from(overlay(0xff)).opacity(0.15 * along))
                    } else {
                        b.opacity(0.3)
                    }
                }),
        )
        .when(active, |b| {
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
        })
}

/// The bar under the tabs: back, forward, read again, the address, what is done with the page, and 「その他」.
fn bar(root: &Root, alone: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let open = root.browser.open();
    let ready = (open.and_then(|open| open.state.as_ref())).is_some_and(|state| state.status == Status::Ready);
    let tab = open.and_then(Open::tab).filter(|_| ready);
    // Where the tab goes is the agent's while it operates it.
    let free = !root.browser.agent_acts();
    let can = tab
        .filter(|_| free)
        .map_or((false, false), |tab| (tab.can_back, tab.can_forward));
    let loading = tab.is_some_and(|tab| tab.loading);
    let has_page = tab.is_some_and(|tab| !tab.url.is_empty());
    let button = (28., 16., RADIUS_MD);
    let small = (28., 15., RADIUS_MD);
    // There is a page to comment on, and an image of it.
    let shows_page = open.is_some_and(|open| open.page().is_some());
    let drawn = shows_page && open.is_some_and(|open| open.frame.is_some());
    let wide = panel_width(root) >= NARROW;
    // The menu opens where the button says what it is.
    let menu_open = root.browser.menu == Some(BarMenu::More);
    let more = if menu_open {
        SharedString::default()
    } else {
        i18n::text("browser-more-actions").into()
    };
    let history = |action: History| cx.listener(move |root: &mut Root, _, _, _| root.browser_history(action));
    let (name, title, action) = if loading {
        ("x", i18n::text("browser-stop-loading"), History::Stop)
    } else {
        ("refresh-cw", i18n::text("common-reload"), History::Reload)
    };
    div()
        .relative()
        .flex_none()
        .h(px(48.))
        .flex()
        .items_center()
        .gap(px(2.))
        .px(px(if alone { 6. } else { 12. }))
        .border_b_1()
        .border_color(border())
        .child(
            tool(
                "browser-back",
                "arrow-left",
                button,
                i18n::text("common-back"),
                false,
                can.0,
            )
            .when(can.0, |b| b.on_click(history(History::Back))),
        )
        .child(
            tool(
                "browser-forward",
                "arrow-right",
                button,
                i18n::text("browser-go-forward"),
                false,
                can.1,
            )
            .when(can.1, |b| b.on_click(history(History::Forward))),
        )
        .child(
            tool("browser-reload", name, small, title, false, has_page && free)
                .when(has_page && free, |b| b.on_click(history(action))),
        )
        .child(address_box(root, ready, alone, cx))
        .child(stack::split(root, shows_page, wide, cx))
        .child(
            tool(
                "browser-camera",
                "camera",
                small,
                i18n::text("browser-attach-image"),
                false,
                drawn,
            )
            .when(drawn, |b| {
                b.on_click(cx.listener(|root, _, _, cx| root.attach_page(cx)))
            }),
        )
        .child(console::console_button(root, shows_page, cx))
        .child(
            div()
                .relative()
                .flex_none()
                .child(
                    tool("browser-more", "ellipsis", button, more, menu_open, ready).when(ready, |b| {
                        b.on_click(cx.listener(|root, _, _, cx| root.toggle_browser_menu(BarMenu::More, cx)))
                    }),
                )
                .when(menu_open && ready, |b| {
                    b.child(div().absolute().inset_0().child(menu(
                        root,
                        tab.map(|tab| tab.url.clone()).filter(|url| !url.is_empty()),
                        cx,
                    )))
                }),
        )
        .when_some(tab.filter(|tab| tab.loading), |b, tab| {
            // How far a page is read is not told: the line runs most of the way, and goes once it is.
            b.child(
                div()
                    .debug_selector(|| "browser-progress".into())
                    .absolute()
                    .left_0()
                    .bottom(px(-1.))
                    .h(px(2.))
                    .bg(FOREGROUND())
                    .with_animation(
                        SharedString::from(format!("browser-progress-{}-{}", tab.id, tab.url)),
                        Tween::new(600, ease::FRAMER_EASE_OUT).animation(),
                        |line, along| line.w(relative(0.92 * along)),
                    ),
            )
        })
}

fn address_box(root: &Root, ready: bool, alone: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let editing = root.browser.editing && ready;
    // The address of the tab an agent operates is not written over.
    let free = !root.browser.agent_acts();
    let url = (root.browser.open().and_then(Open::tab)).map_or("", |tab| tab.url.as_str());
    let mark = if url.is_empty() {
        "search"
    } else if address::is_secure(url) {
        "lock"
    } else {
        "globe"
    };
    let (host, rest) = address::parts(url);
    let whole = url.to_owned();
    div()
        .id("browser-address")
        .debug_selector(|| "browser-address".into())
        .relative()
        .flex_1()
        .min_w_0()
        .h(px(32.))
        .mx(px(if alone { 2. } else { 6. }))
        .px_3()
        .flex()
        .items_center()
        .gap_2()
        .rounded_full()
        .border_1()
        .border_color(if editing { border_hover() } else { border() })
        .bg(if editing { SURFACE_RAISED() } else { SURFACE() })
        .when(!free && !editing, |b| b.opacity(0.6))
        .hover_now(move |b| {
            if free || editing {
                b.border_color(border_hover())
            } else {
                b
            }
        })
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(MUTED_FG())
        .child(icon(mark, 14., if editing { FOREGROUND() } else { MUTED_FG() }))
        .map(|b| {
            if editing {
                b.child(div().flex_1().min_w_0().child(root.browser.address.clone()))
            } else {
                b.child(
                    div()
                        .debug_selector(|| "browser-url".into())
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .map(|b| {
                            if url.is_empty() {
                                b.text_color(SUBTLE_FG()).child(i18n::text("browser-address-hint"))
                            } else {
                                b.child(div().flex_none().text_color(FOREGROUND()).child(host))
                                    .child(div().min_w_0().truncate().child(rest))
                            }
                        }),
                )
                .when(ready && free, |b| {
                    b.cursor_text()
                        .on_click(cx.listener(move |root, _, window, cx| root.write_address(&whole, window, cx)))
                })
            }
        })
        .when(editing, |b| {
            b.child(div().absolute().inset_0().children(suggestions(root, alone, cx)))
        })
}

/// The pages offered as the address is written, or what is wrong with it.
fn suggestions(root: &Root, alone: bool, cx: &Context<Root>) -> Option<AnyElement> {
    let mut rows: Vec<AnyElement> = Vec::new();
    if let Some(error) = root.browser.address_error {
        rows.push(
            div()
                .debug_selector(|| "browser-address-error".into())
                .px(px(10.))
                .py(px(6.))
                .text_size(px(13.))
                .text_color(rgb(RED_400))
                .child(i18n::text(error))
                .into_any_element(),
        );
    }
    let ports = root.browser.open().map_or(&[][..], |open| &open.ports.list);
    if !ports.is_empty() {
        rows.push(menu_title(i18n::text("browser-ports")));
    }
    for port in ports {
        let place = format!("localhost:{}", port.port);
        let url = format!("http://{place}/");
        rows.push(
            menu_row(format!("browser-suggested-{place}"), "globe", place.into(), true)
                .children(port.process.clone().map(note))
                .on_click(cx.listener(move |root, _, _, cx| root.browser_go(url.clone(), cx)))
                .into_any_element(),
        );
    }
    let recent = root.recent_pages();
    if !recent.is_empty() {
        rows.push(menu_title(i18n::text("browser-recent-pages")));
    }
    for (_, url) in recent {
        let (host, rest) = address::parts(&url);
        rows.push(
            menu_row(
                format!("browser-suggested-{url}"),
                "history",
                format!("{host}{rest}").into(),
                true,
            )
            .on_click(cx.listener(move |root, _, _, cx| root.browser_go(url.clone(), cx)))
            .into_any_element(),
        );
    }
    let panel = panel_width(root);
    (!rows.is_empty()).then(|| {
        div()
            .size_full()
            .child(AnchoredList::new(
                "browser-suggestions",
                Side::Roomier,
                (panel - beside_address(panel, alone)).max(MENU),
                &root.browser.menu_scroll,
                rows,
            ))
            .into_any_element()
    })
}

fn menu_title(title: Cow<'static, str>) -> AnyElement {
    div()
        .px(px(10.))
        .pt_1()
        .pb(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(MUTED_FG())
        .child(title)
        .into_any_element()
}

fn note(text: String) -> Div {
    div()
        .flex_none()
        .max_w(px(120.))
        .truncate()
        .text_size(px(12.))
        .text_color(SUBTLE_FG())
        .child(text)
}

pub(super) fn menu_row(id: String, name: &'static str, label: SharedString, enabled: bool) -> Hovered<Stateful<Div>> {
    let seen = id.clone();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || seen)
        .w_full()
        .min_h(px(36.))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .rounded(px(12.))
        .text_size(px(13.5))
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_100())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.4))
        .child(icon(name, 16., SUBTLE_FG()))
        .child(div().flex_1().min_w_0().truncate().child(label))
        .hover_now(move |b| if enabled { b.bg(SURFACE_HOVER()) } else { b })
}

/// 「その他」: how wide the page is laid out, and what is done with it.
fn menu(root: &Root, url: Option<String>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let mut rows = vec![menu_title(i18n::text("browser-page-width"))];
    for width in PageWidth::ALL {
        let (id, name, label, wide) = match width {
            PageWidth::Panel => ("panel", "monitor", "browser-width-of-panel", None),
            PageWidth::Tablet => ("tablet", "monitor", "browser-width-of-tablet", Some("768px")),
            PageWidth::Phone => ("phone", "smartphone", "browser-width-of-phone", Some("390px")),
        };
        let picked = root.browser.width == width;
        rows.push(
            menu_row(format!("browser-width-{id}"), name, i18n::text(label).into(), true)
                .when_some(wide.filter(|_| !picked), |b, wide| b.child(note(wide.into())))
                .when(picked, |b| b.child(icon("check", 16., NEUTRAL_100())))
                .on_click(cx.listener(move |root, _, _, cx| root.pick_page_width(width, cx)))
                .into_any_element(),
        );
    }
    rows.push(div().my(px(6.)).h(px(1.)).w_full().bg(border()).into_any_element());
    let url = url.as_deref().and_then(address::outside);
    let has = url.is_some();
    rows.push(
        menu_row(
            "browser-open-outside".into(),
            "external-link",
            i18n::text("browser-open-in-default").into(),
            has,
        )
        .when_some(url, |b, url| {
            b.on_click(cx.listener(move |root, _, _, cx| {
                root.browser.menu = None;
                cx.open_url(&url);
                root.browser_changed(cx);
            }))
        })
        .into_any_element(),
    );
    rows.push(
        menu_row(
            "browser-clear-data".into(),
            "trash-2",
            i18n::text("browser-clear-site-data").into(),
            true,
        )
        .text_color(DESTRUCTIVE())
        .on_click(cx.listener(|root, _, _, cx| root.ask_browser_data(cx)))
        .into_any_element(),
    );
    AnchoredList::new("browser-menu", Side::Roomier, MENU, &root.browser.menu_scroll, rows)
        .on_mouse_down_out(cx.listener(|root, _, _, cx| root.dismiss_browser_menu(cx)))
}

/// What an empty tab offers: the ports listened on, and the pages opened of late.
fn new_tab(root: &Root, cx: &Context<Root>) -> AnyElement {
    let ports = root.browser.open().map_or(&[][..], |open| &open.ports.list);
    let ports: Vec<AnyElement> = ports
        .iter()
        .map(|port| {
            let place = format!("localhost:{}", port.port);
            let url = format!("http://{place}/");
            offered(format!("browser-port-{}", port.port), "globe", cx, url)
                .child(div().flex_1().min_w_0().truncate().font_family(MONO).child(place))
                .children(
                    port.process
                        .clone()
                        .map(|process| div().flex_none().tw_text_xs().text_color(MUTED_FG()).child(process)),
                )
                .into_any_element()
        })
        .collect();
    let recent: Vec<AnyElement> = (root.recent_pages().into_iter().enumerate())
        .map(|(i, (title, url))| {
            let (host, rest) = address::parts(&url);
            let place = format!("{host}{rest}");
            let title = if title.is_empty() { place.clone() } else { title };
            offered(format!("browser-recent-{i}"), "history", cx, url)
                .child(div().flex_1().min_w_0().truncate().child(title))
                .child(
                    div()
                        .max_w(relative(0.5))
                        .truncate()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(place),
                )
                .into_any_element()
        })
        .collect();
    let heading = |text: String| {
        div()
            .mb_2()
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(MUTED_FG())
            .child(text)
    };
    div()
        .debug_selector(|| "browser-new-tab".into())
        .px_4()
        .py(px(24.))
        .when(!ports.is_empty(), |b| {
            b.child(heading(i18n::text_with(
                "browser-ports-of",
                [("server", root.browser_machine().into())],
            )))
            .child(list(ports))
        })
        .when(!recent.is_empty(), |b| {
            b.child(heading(i18n::text("browser-recent-pages").into()))
                .child(list(recent))
        })
        .into_any_element()
}

fn list(rows: Vec<AnyElement>) -> impl IntoElement {
    div()
        .mb(px(24.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .overflow_hidden()
        .children(
            rows.into_iter()
                .enumerate()
                .map(|(i, row)| div().when(i > 0, |b| b.border_t_1().border_color(border())).child(row)),
        )
}

fn offered(id: String, name: &'static str, cx: &Context<Root>, url: String) -> Hovered<Stateful<Div>> {
    let seen = id.clone();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || seen)
        .h(px(40.))
        .px_3()
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(13.))
        .line_height(px(20.))
        .cursor_pointer()
        .child(icon(name, 14., MUTED_FG()))
        .hover_now(|b| b.bg(SURFACE_RAISED()))
        .on_click(cx.listener(move |root, _, _, cx| root.browser_go(url.clone(), cx)))
}

fn render_trouble(trouble: Trouble<'_>, cx: &Context<Root>) -> AnyElement {
    let action = |id: &'static str, name: Option<&'static str>, label: SharedString| {
        panel_button(id, true)
            .debug_selector(move || id.into())
            .children(name.map(|name| icon(name, 14., MUTED_FG())))
            .child(label)
    };
    let buttons: Vec<AnyElement> = match trouble.act {
        Act::None => vec![],
        Act::Install => vec![
            action("browser-install", None, i18n::text("browser-fetch-chromium").into())
                .on_click(cx.listener(|root, _, _, _| root.install_browser()))
                .into_any_element(),
        ],
        Act::Restart => vec![
            action("browser-again", Some("refresh-cw"), i18n::text("common-retry").into())
                .on_click(cx.listener(|root, _, _, cx| root.restart_browser(cx)))
                .into_any_element(),
        ],
        Act::Again(ports) => {
            let again = action("browser-again", Some("refresh-cw"), i18n::text("common-retry").into())
                .on_click(cx.listener(|root, _, _, _| root.browser_history(History::Reload)))
                .into_any_element();
            let other = ports.first().map(|port| {
                let place = format!("localhost:{}", port.port);
                let url = format!("http://{place}/");
                action(
                    "browser-open-other",
                    None,
                    i18n::text_with("browser-open-place", [("place", place.as_str().into())]).into(),
                )
                .on_click(cx.listener(move |root, _, _, cx| root.browser_go(url.clone(), cx)))
                .into_any_element()
            });
            std::iter::once(again).chain(other).collect()
        }
    };
    div()
        .debug_selector(|| "browser-trouble".into())
        .min_h_full()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .child(
            div()
                .max_w(px(380.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().mb_2().child(icon(trouble.icon, 28., SUBTLE_FG())))
                .child(
                    div()
                        .text_size(px(16.))
                        .line_height(px(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(trouble.title),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .line_height(px(22.))
                        .text_color(MUTED_FG())
                        .child(trouble.text),
                )
                .when(!buttons.is_empty(), |b| {
                    b.child(div().mt_3().flex().flex_wrap().gap_2().children(buttons))
                }),
        )
        .into_any_element()
}
