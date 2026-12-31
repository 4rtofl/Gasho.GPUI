// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The notices of plugins at the bottom of the screen (`notify`, 4rtofl/Gasho.GPUI#861), as gasho-web's
//! `components/plugin-notices.tsx`: one under the other, the newest last. One goes by itself after a while, but not
//! while it is pointed at or has the focus; one of an error stays until it is closed.

use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::plugin_views::{Notice, Tone};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Entity, FocusHandle, FontWeight, SharedString, Task, Window, deferred,
    div, prelude::*, px,
};
use serde_json::json;

use super::super::anim::HoverColorsExt;
use super::super::dialogs::MODAL_PRIORITY;
use super::super::icons::icon;
use super::super::tab_stops::{BUTTON_KEYS, Stops, pressable};
use super::super::theme::*;
use super::super::touch::ScrollsDown as _;
use super::super::{Link, Root};
use super::Layer;

/// The most notices shown at once: the newest.
const MOST: usize = 4;
/// How long one shows; longer with a button, which takes a moment to read and to reach.
const SHOWN: Duration = Duration::from_secs(6);
const WITH_BUTTON: Duration = Duration::from_secs(12);
/// The events of the notices' buttons are numbered from here, apart from those of the views' own.
const BY_BUTTON: u64 = 1 << 32;
/// How wide one is.
const WIDTH: f32 = 384.;
/// How much a line of `toast` takes at the bottom of a narrow window, under them.
const TOAST: f32 = 50.;

/// Whether the event `n` of a view is of a notice's button.
pub(super) fn by_button(n: u64) -> bool {
    n >= BY_BUTTON
}

#[derive(Default)]
pub(super) struct Notices {
    said: u64,
    shown: Vec<Shown>,
    stops: Stops,
}

struct Shown {
    n: u64,
    notice: Notice,
    /// The view it is of, which its button is pressed in.
    of: Option<String>,
    /// It is pointed at.
    held: bool,
    /// Around it.
    focus: FocusHandle,
    gone: Option<Task<()>>,
}

impl Notices {
    /// Whether one of them is of the view `instance`: its button is there while the view is.
    pub(super) fn has(&self, instance: &str) -> bool {
        self.shown.iter().any(|shown| shown.of.as_deref() == Some(instance))
    }

    /// What each says, and whether it is of an error.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn said_for_test(&self) -> Vec<(String, bool)> {
        (self.shown.iter())
            .map(|shown| (shown.notice.message.clone(), shown.notice.tone == Tone::Error))
            .collect()
    }

    /// Those shown, over `toasts` lines of `toast`; `open` says whether a view is.
    pub(super) fn render(
        &self,
        narrow: bool,
        toasts: usize,
        open: impl Fn(&str) -> bool,
        root: &Entity<Root>,
        cx: &Context<Layer>,
    ) -> Option<AnyElement> {
        if self.shown.is_empty() {
            return None;
        }
        let shown = self.shown.iter().map(|shown| {
            let open = shown.of.as_deref().is_some_and(&open);
            self.card(shown, open, root, cx)
        });
        let notices = div()
            .absolute()
            .bottom(px(12. + if narrow { toasts as f32 * TOAST } else { 0. }))
            .right(px(if narrow { 12. } else { 16. }))
            .when_else(narrow, |n| n.left(px(12.)), |n| n.w(px(WIDTH)))
            .flex()
            .flex_col()
            .when_else(narrow, |n| n.items_center(), |n| n.items_end())
            .gap(px(8.))
            .children(shown);
        Some(deferred(notices).with_priority(MODAL_PRIORITY).into_any_element())
    }

    fn card(&self, shown: &Shown, open: bool, root: &Entity<Root>, cx: &App) -> AnyElement {
        let n = shown.n;
        let Notice {
            message,
            tone,
            detail,
            button,
        } = &shown.notice;
        let (name, color) = match tone {
            Tone::Info => ("info", SKY_400),
            Tone::Success => ("circle-check", EMERALD_400),
            Tone::Warning => ("triangle-alert", AMBER_400),
            Tone::Error => ("circle-alert", RED_400),
        };
        let hold = root.downgrade();
        let id = |what: &str| SharedString::from(format!("plugin-notice-{n}{what}"));
        let control = |what: &str| {
            let id = id(what);
            div()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .flex_none()
                .cursor_pointer()
                .rounded(px(RADIUS_MD))
        };
        let press = |act: fn(&mut Root, u64, &mut Context<Root>)| {
            let root = root.downgrade();
            Some(move |_: &mut Window, cx: &mut App| {
                root.update(cx, |root, cx| act(root, n, cx)).ok();
            })
        };
        let button = button.as_ref().filter(|_| open).map(|button| {
            pressable(
                control("-button")
                    .border_1()
                    .border_color(border())
                    .px(px(8.))
                    .py(px(2.))
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .hover_now(|b| b.bg(SECONDARY()))
                    .child(button.label.clone()),
                &self.stops.get(id("-button"), cx),
                BUTTON_KEYS,
                press(Root::press_plugin_notice),
            )
        });
        let close = pressable(
            control("-close")
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .hover_now(|b| b.bg(SECONDARY()))
                .child(icon("x", 14., MUTED_FG())),
            &self.stops.get(id("-close"), cx),
            BUTTON_KEYS,
            press(Root::close_plugin_notice),
        );
        let words = div()
            .flex_1()
            .min_w_0()
            .child(message.clone())
            .children(detail.clone().map(|detail| {
                div()
                    .id(id("-detail"))
                    .mt(px(2.))
                    .max_h(px(128.))
                    .scroll_down()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(detail)
            }));
        div()
            .id(id(""))
            .debug_selector({
                let id = id("");
                move || id.to_string()
            })
            .track_focus(&shown.focus)
            .occlude()
            .on_hover(move |hovered, _, cx| {
                hold.update(cx, |root, cx| root.hold_plugin_notice(n, *hovered, cx))
                    .ok();
            })
            .w_full()
            .max_w(px(WIDTH))
            .flex()
            .items_start()
            .gap(px(10.))
            .pl(px(12.))
            .pr(px(8.))
            .py(px(10.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(SURFACE())
            .text_color(FOREGROUND())
            .tw_text_sm()
            .shadow(TwShadow::Lg.layers())
            .child(div().flex_none().mt(px(2.)).child(icon(name, 16., rgb(color))))
            .child(words)
            .children(button)
            .child(close)
            .into_any_element()
    }
}

impl Root {
    /// Shows `notice`, of the view `of`.
    pub(super) fn plugin_notice(&mut self, notice: Notice, of: Option<String>, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        let Some(live) = self.live_mut() else { return };
        let notices = &mut live.plugin_views.notices;
        notices.said += 1;
        let n = notices.said;
        notices.shown.push(Shown {
            n,
            notice,
            of,
            held: false,
            focus,
            gone: None,
        });
        let past = notices.shown.len().saturating_sub(MOST);
        notices.shown.drain(..past);
        self.end_plugin_notice_later(n, cx);
        self.redraw_plugin_layer(cx);
    }

    /// Tells the person what went wrong with what a plugin asked: the plugin does not hear of it.
    pub(super) fn plugin_notice_of(&mut self, why: String, tone: Tone, cx: &mut Context<Self>) {
        let notice = Notice {
            message: why,
            tone,
            detail: None,
            button: None,
        };
        self.plugin_notice(notice, None, cx);
    }

    /// Tells the person why what they did in a view of `plugin` failed, once that is closed and cannot say it.
    pub(super) fn plugin_failed_closed(&mut self, plugin: &str, why: &str, cx: &mut Context<Self>) {
        let why = self.said_of_plugin(plugin, why);
        self.plugin_notice_of(why, Tone::Error, cx);
    }

    /// So once, while a notice says the same.
    pub(super) fn plugin_failed_once(&mut self, plugin: &str, why: &str, cx: &mut Context<Self>) {
        let why = self.said_of_plugin(plugin, why);
        let said = self.live_mut().is_some_and(|live| {
            let mut shown = live.plugin_views.notices.shown.iter();
            shown.any(|shown| shown.of.is_none() && shown.notice.message == why)
        });
        if !said {
            self.plugin_notice_of(why, Tone::Error, cx);
        }
    }

    fn said_of_plugin(&mut self, plugin: &str, why: &str) -> String {
        let info = self.live_mut().and_then(|live| super::plugin(live, plugin));
        i18n::text_with(
            "plugins-says",
            [
                ("plugin", info.map_or(plugin, |info| info.name()).into()),
                ("why", why.into()),
            ],
        )
    }

    fn end_plugin_notice_later(&mut self, n: u64, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(shown) = live.plugin_views.notices.shown.iter_mut().find(|shown| shown.n == n) else {
            return;
        };
        if shown.held || shown.notice.tone == Tone::Error {
            shown.gone = None;
            return;
        }
        let wait = if shown.notice.button.is_some() {
            WITH_BUTTON
        } else {
            SHOWN
        };
        let focus = shown.focus.clone();
        shown.gone = Some(cx.spawn(async move |root, cx| {
            let keyed = |window: &AnyWindowHandle, cx: &mut App| {
                (window.update(cx, |_, window, cx| focus.contains_focused(window, cx))).unwrap_or(false)
            };
            loop {
                cx.background_executor().timer(wait).await;
                if !cx.update(|cx| cx.windows().iter().any(|window| keyed(window, cx))) {
                    break;
                }
            }
            root.update(cx, |root, cx| root.close_plugin_notice(n, cx)).ok();
        }));
    }

    fn hold_plugin_notice(&mut self, n: u64, held: bool, cx: &mut Context<Self>) {
        let shown = self
            .live_mut()
            .and_then(|live| (live.plugin_views.notices.shown.iter_mut()).find(|shown| shown.n == n));
        if let Some(shown) = shown {
            shown.held = held;
            self.end_plugin_notice_later(n, cx);
        }
    }

    fn close_plugin_notice(&mut self, n: u64, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.notices.shown.retain(|shown| shown.n != n);
        }
        self.redraw_plugin_layer(cx);
        // The keys it may have had go back to the screen.
        cx.notify();
    }

    /// The button of the notice `n`: its action is done in the view it is of, and it closes. While that cannot be told
    /// anything, it stays, and another says why, once.
    fn press_plugin_notice(&mut self, n: u64, cx: &mut Context<Self>) {
        let shown = self
            .live_mut()
            .and_then(|live| (live.plugin_views.notices.shown.iter()).find(|shown| shown.n == n));
        let asked = shown.and_then(|shown| Some((shown.of.clone()?, shown.notice.button.clone()?.action)));
        let view = asked.and_then(|(instance, action)| {
            let live = self.live_mut()?;
            let online = matches!(live.link, Link::Online);
            Some((live.plugin_views.get(&instance)?.clone(), action, online))
        });
        let why = view.as_ref().and_then(|(view, _, online)| {
            let view = view.read(cx);
            Some((view.key.plugin.clone(), view.cannot_tell(*online)?))
        });
        if let Some((plugin, why)) = why {
            self.plugin_failed_once(&plugin, &why, cx);
            return;
        }
        self.close_plugin_notice(n, cx);
        if let Some((view, action, _)) = view {
            let event = json!({"action": action, "value": {"tag": "none"}});
            self.send_plugin_event(&view, BY_BUTTON + n, event, cx);
        }
    }
}
