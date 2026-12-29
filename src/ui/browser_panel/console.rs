// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The page's Console under the page: how many errors it has is told with the tabs, and what it says is asked for while
//! it is open. It is read again as the errors or the page change, and now and then for the rest, which nothing tells of.

use std::time::Duration;

use gasho_gpui::browser::Request;
use gasho_gpui::browser::console::{Entry, Level, Read, text};
use gasho_gpui::i18n;
use gpui::{AnyElement, Context, Div, FontWeight, ScrollHandle, Task, div, prelude::*, px};

use super::super::Root;
use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::touch::ScrollsDown as _;
use super::ANSWERED;
use super::look::tool;

const HEIGHT: f32 = 188.;
/// How often it is read again while it is seen.
const AGAIN: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Console {
    pub(super) shown: bool,
    asked: Option<String>,
    /// More came as it was read.
    again: bool,
    /// The page read, and how many errors it had: its tab, its address.
    of: Option<(String, String, u32)>,
    pub(super) entries: Vec<Entry>,
    error: Option<String>,
    scroll: ScrollHandle,
    reading: Option<Task<()>>,
}

impl Console {
    /// The view it was read by is gone: it is read again by the next.
    pub(super) fn forget(&mut self) {
        self.asked = None;
        self.again = false;
        self.of = None;
        self.entries.clear();
        self.error = None;
    }

    /// Its end is in view, and is to stay so as more comes.
    fn at_end(&self) -> bool {
        -self.scroll.offset().y >= self.scroll.max_offset().y - px(4.)
    }
}

impl Root {
    /// How many errors the Console of the page shown has.
    pub(super) fn console_errors(&self) -> u32 {
        (self.browser.open().and_then(|open| open.page())).map_or(0, |tab| tab.errors)
    }

    pub(super) fn toggle_console(&mut self, cx: &mut Context<Self>) {
        let console = &mut self.browser.console;
        console.shown = !console.shown;
        console.forget();
        console.reading = console.shown.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(AGAIN).await;
                    let read = this.update(cx, |this, cx| {
                        if this.browser.open().is_some_and(|open| open.seen) {
                            this.read_console(false, cx);
                        }
                    });
                    if read.is_err() {
                        break;
                    }
                }
            })
        });
        self.sync_console(cx);
        self.browser_changed(cx);
    }

    /// Reads the Console open, where the page or its errors are others than those read.
    pub(super) fn sync_console(&mut self, cx: &mut Context<Self>) {
        if !self.browser.console.shown {
            return;
        }
        let now =
            (self.browser.open().and_then(|open| open.page())).map(|tab| (tab.id.clone(), tab.url.clone(), tab.errors));
        let console = &mut self.browser.console;
        if console.of == now {
            return;
        }
        let page = |of: &Option<(String, String, u32)>| of.as_ref().map(|(tab, url, _)| (tab.clone(), url.clone()));
        if page(&console.of) != page(&now) {
            console.entries.clear();
            console.error = None;
        }
        let there = now.is_some();
        console.of = now;
        if there {
            self.read_console(true, cx);
        }
    }

    /// Asks for what the Console has; `new`, there is more than what is being read.
    fn read_console(&mut self, new: bool, cx: &mut Context<Self>) {
        if self.browser.console.asked.is_some() {
            self.browser.console.again |= new;
            return;
        }
        let Some((view, tab)) = (self.browser.open()).and_then(|open| Some((open.id.clone(), open.page()?.id.clone())))
        else {
            return;
        };
        let request = self.request_id();
        self.browser.console.asked = Some(request.clone());
        self.browser_send(Request::ConsoleGet {
            view,
            request_id: request.clone(),
            tab,
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, cx| {
                if this.console_answered(&request) {
                    this.read_console_again(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether `request` is what is waited for: it is no more.
    fn console_answered(&mut self, request: &str) -> bool {
        (self.browser.console.asked.take_if(|asked| asked == request)).is_some()
    }

    fn read_console_again(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.browser.console.again) {
            self.read_console(false, cx);
        }
    }

    pub(super) fn console_read(&mut self, read: Read, cx: &mut Context<Self>) {
        if self.browser.view_mut(&read.view).is_none() || !self.console_answered(&read.request_id) {
            return;
        }
        let shown = (self.browser.open().and_then(|open| open.page())).is_some_and(|tab| tab.id == read.tab);
        let console = &mut self.browser.console;
        if shown && (console.entries != read.entries || console.error != read.error) {
            let follows = console.entries.is_empty() || console.at_end();
            if read.error.is_none() {
                console.entries = read.entries;
            }
            console.error = read.error;
            if follows {
                console.scroll.scroll_to_bottom();
            }
            self.browser_changed(cx);
        }
        self.read_console_again(cx);
    }

    pub(super) fn console_refused(&mut self, request: &str, error: String, cx: &mut Context<Self>) {
        if self.console_answered(request) {
            self.browser.console.error = Some(error);
            self.browser_changed(cx);
        }
    }

    fn attach_console(&mut self, cx: &mut Context<Self>) {
        let console = &self.browser.console;
        let Some((_, url, _)) = console.of.as_ref().filter(|_| !console.entries.is_empty()) else {
            return;
        };
        let text = text(url, &console.entries);
        self.attach_of_page("console".into(), "txt", "text/plain".into(), text.into_bytes(), cx);
    }
}

/// The button of the bar, with how many errors there are.
pub(super) fn console_button(root: &Root, has_page: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let errors = root.console_errors();
    let title = if errors > 0 {
        i18n::text_with("browser-console-errors", [("count", errors.into())])
    } else {
        "Console".into()
    };
    let shown = root.browser.console.shown;
    div()
        .relative()
        .flex_none()
        .child(
            tool(
                "browser-console-button",
                "code",
                (28., 15., RADIUS_MD),
                title,
                shown,
                has_page,
            )
            .when(has_page, |b| {
                b.on_click(cx.listener(|root, _, _, cx| root.toggle_console(cx)))
            }),
        )
        .when(errors > 0, |b| {
            b.child(error_count(errors).absolute().top(px(1.)).right_0())
        })
}

/// How many `errors` there are, over the button.
pub(super) fn error_count(errors: u32) -> Div {
    div()
        .debug_selector(|| "browser-console-count".into())
        .min_w(px(14.))
        .h(px(14.))
        .px(px(3.))
        .flex()
        .justify_center()
        .rounded(px(9.))
        .bg(DESTRUCTIVE())
        .text_color(BACKGROUND())
        .text_size(px(10.))
        .line_height(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(if errors > 99 {
            "99+".to_owned()
        } else {
            errors.to_string()
        })
}

pub(super) fn render(root: &Root, cx: &Context<Root>) -> AnyElement {
    let console = &root.browser.console;
    let can = !console.entries.is_empty();
    let small = (28., 14., RADIUS_MD);
    let said = |text: String| {
        div()
            .px_4()
            .py_2()
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(MUTED_FG())
            .child(text)
            .into_any_element()
    };
    let rows: Vec<AnyElement> = if let Some(error) = &console.error {
        vec![said(error.clone())]
    } else if !can {
        vec![said(i18n::text("browser-console-empty").into())]
    } else {
        (console.entries.iter().enumerate())
            .map(|(i, entry)| render_entry(i, entry).into_any_element())
            .collect()
    };
    div()
        .id("browser-console")
        .debug_selector(|| "browser-console".into())
        .flex_none()
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(border())
        .bg(BACKGROUND())
        .child(
            div()
                .flex_none()
                .h(px(40.))
                .flex()
                .items_center()
                .gap(px(6.))
                .pl_4()
                .pr_2()
                .text_size(px(13.))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .child("Console")
                .child(div().flex_1())
                .child(
                    div()
                        .id("browser-console-attach")
                        .debug_selector(|| "browser-console-attach".into())
                        .h(px(28.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(border())
                        .tw_text_xs()
                        .when(!can, |b| b.opacity(0.5))
                        .when(can, |b| {
                            b.cursor_pointer()
                                .on_click(cx.listener(|root, _, _, cx| root.attach_console(cx)))
                        })
                        .hover_now(move |b| if can { b.bg(SURFACE_RAISED()) } else { b })
                        .child(icon("paperclip", 12., FOREGROUND()))
                        .child(i18n::text("browser-console-attach")),
                )
                .child(
                    tool(
                        "browser-console-close",
                        "x",
                        small,
                        i18n::text("common-close"),
                        false,
                        true,
                    )
                    .on_click(cx.listener(|root, _, _, cx| root.toggle_console(cx))),
                ),
        )
        .child(
            div().flex_1().min_h_0().flex().flex_col().child(
                div()
                    .id("browser-console-list")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .track_scroll(&console.scroll)
                    .child(div().pb_2().children(rows))
                    .scrollbars()
                    .handle(&console.scroll),
            ),
        )
        .into_any_element()
}

pub(super) fn render_entry(i: usize, entry: &Entry) -> Div {
    let is_error = entry.level == Level::Error;
    div()
        .debug_selector(move || format!("browser-console-entry-{i}"))
        .flex()
        .gap_3()
        .px_4()
        .py(px(3.))
        .border_t_1()
        .border_color(alpha(border(), 0x66))
        .font_family(MONO)
        .text_size(px(12.))
        .line_height(px(18.))
        .text_color(match entry.level {
            Level::Error => DESTRUCTIVE(),
            Level::Warning => rgb(AMBER_400),
            Level::Info => MUTED_FG(),
        })
        .when(is_error, |b| b.bg(alpha(DESTRUCTIVE(), 0x0f)))
        .child(div().flex_1().min_w_0().child(entry.text.clone()))
        .children(entry.source.clone().map(|source| {
            div()
                .flex_none()
                .max_w(px(200.))
                .truncate()
                .text_color(SUBTLE_FG())
                .child(source)
        }))
}
