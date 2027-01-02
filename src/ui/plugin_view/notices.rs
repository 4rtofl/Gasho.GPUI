// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The notices of plugins at the bottom of the screen (`notify`, 4rtofl/Gasho.GPUI#861), as gasho-web's
//! `components/plugin-notices.tsx`, and their toasts (`toast`): one under the other, the newest last. One goes by
//! itself after a while, but not while it is pointed at or has the focus; one of an error stays until it is closed.

use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::notice_queue::{NoticeId, NoticeQueue};
use gasho_gpui::plugin_views::{Notice, Tone};
use gasho_gpui_ui_kit::toast::{self, Toast, ToastEvent, ToastHandle, ToastHost};
use gpui::{App, Context, Entity, SharedString, Task, Window, px};
use serde_json::json;
use web_time::Instant;

use super::super::{Link, Root};

/// The most notices shown at once: the newest.
const MOST: usize = 4;
/// How long one shows; longer with a button, which takes a moment to read and to reach.
const SHOWN: Duration = Duration::from_secs(6);
const WITH_BUTTON: Duration = Duration::from_secs(12);
/// The most toasts shown at once, and how long one shows.
const MOST_TOASTS: usize = 3;
const TOAST_SHOWN: Duration = Duration::from_secs(5);
/// The events of the notices' buttons are numbered from here, apart from those of the views' own.
const BY_BUTTON: u64 = 1 << 32;
/// How much a toast takes at the bottom of a narrow window, under the notices.
const TOAST: f32 = 50.;

/// Whether the event `n` of a view is of a notice's button.
pub(super) fn by_button(n: u64) -> bool {
    n >= BY_BUTTON
}

pub(super) struct Notices {
    cards: NoticeQueue<Card>,
    toasts: NoticeQueue<SharedString>,
    /// Which of the cards has the pointer or the focus.
    held: ToastHandle<NoticeId>,
    drawn_toasts: ToastHandle<NoticeId>,
    /// How many of their buttons did their action, which numbers the events of it.
    pressed: u64,
    /// Waits for the next of them all to go.
    next: Option<Task<()>>,
}

struct Card {
    notice: Notice,
    /// The view it is of, which its button is pressed in.
    of: Option<String>,
}

impl Card {
    /// How long it shows, if it goes by itself.
    fn shows_for(&self) -> Option<Duration> {
        match (self.notice.tone, &self.notice.button) {
            (Tone::Error, _) => None,
            (_, Some(_)) => Some(WITH_BUTTON),
            (_, None) => Some(SHOWN),
        }
    }

    /// Whether it has its button: while its view is `open`.
    fn has_button(&self, open: impl Fn(&str) -> bool) -> bool {
        self.notice.button.is_some() && self.of.as_deref().is_some_and(open)
    }

    /// As it is drawn, `with_button` or without.
    fn toast(&self, with_button: bool) -> Toast {
        let Notice {
            message,
            tone,
            detail,
            button,
        } = &self.notice;
        let tone = match tone {
            Tone::Info => toast::Tone::Info,
            Tone::Success => toast::Tone::Success,
            Tone::Warning => toast::Tone::Warning,
            Tone::Error => toast::Tone::Error,
        };
        let mut toast = Toast::new(tone, message.clone());
        if let Some(detail) = detail {
            toast = toast.detail(detail.clone());
        }
        if let Some(button) = button.as_ref().filter(|_| with_button) {
            toast = toast.action(button.label.clone());
        }
        toast
    }
}

impl Default for Notices {
    fn default() -> Self {
        Self {
            cards: NoticeQueue::new(MOST),
            toasts: NoticeQueue::new(MOST_TOASTS),
            held: ToastHandle::default(),
            drawn_toasts: ToastHandle::default(),
            pressed: 0,
            next: None,
        }
    }
}

impl Notices {
    /// Whether one of them is of the view `instance`: its button is there while the view is.
    pub(super) fn has(&self, instance: &str) -> bool {
        self.cards.iter().any(|(_, card)| card.of.as_deref() == Some(instance))
    }

    /// What each says, and whether it is of an error.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn said_for_test(&self) -> Vec<(String, bool)> {
        (self.cards.iter())
            .map(|(_, card)| {
                let of_error = card.notice.tone == Tone::Error;
                (card.notice.message.clone(), of_error)
            })
            .collect()
    }

    /// The toasts and, over them in a `narrow` window, the notices; `open` says whether a view is.
    pub(super) fn render(
        &self,
        narrow: bool,
        open: impl Fn(&str) -> bool,
        root: &Entity<Root>,
    ) -> [ToastHost<NoticeId>; 2] {
        let mut toasts = ToastHost::new("plugin-toast", &self.drawn_toasts, |_, _, _| {}).middle();
        for (id, message) in self.toasts.iter() {
            toasts = toasts.toast(id, Toast::line(message.clone()));
        }
        let under = if narrow { self.toasts.iter().len() } else { 0 };
        let root = root.downgrade();
        let mut notices = ToastHost::new("plugin-notice", &self.held, move |event, _, cx| {
            root.update(cx, |root, cx| root.plugin_notice_event(event, cx)).ok();
        })
        .narrow(narrow)
        .raised(px(under as f32 * TOAST));
        for (id, card) in self.cards.iter() {
            notices = notices.toast(id, card.toast(card.has_button(&open)));
        }
        [toasts, notices]
    }

    fn card(&self, id: NoticeId) -> Option<&Card> {
        self.cards.iter().find(|(of, _)| *of == id).map(|(_, card)| card)
    }

    /// Whether the × or the button of one shown has the focus; `open` says whether a view is. One that went has it until
    /// the notices are drawn again.
    fn focused(&self, open: impl Fn(&str) -> bool, window: &Window) -> bool {
        (self.cards.iter()).any(|(id, card)| self.held.control_focused(id, card.has_button(&open), window))
    }

    /// The notice `id` has its whole time again, from `now`.
    fn count_anew(&mut self, id: NoticeId, now: Instant) {
        let shows_for = self.card(id).and_then(Card::shows_for);
        self.cards.set_deadline(id, shows_for.map(|time| now + time));
    }
}

impl Root {
    /// Whether a control of a notice has the focus, which [`Root`], drawn again, leaves there: not while what is open
    /// over the screen is to have it.
    pub(in crate::ui) fn plugin_notice_focused(&self, window: &Window, cx: &App) -> bool {
        self.plugin_views().is_some_and(|views| {
            views.notices.focused(|instance| views.get(instance).is_some(), window)
                && !(self.dialog_open(cx) || self.keys_over_dialogs(cx) || views.dialog_open())
        })
    }

    /// Whether any plugin notice card is currently shown over the screen.
    pub(in crate::ui) fn has_plugin_notices(&self) -> bool {
        self.plugin_views()
            .is_some_and(|views| views.notices.cards.iter().next().is_some())
    }

    /// Shows `notice`, of the view `of`.
    pub(super) fn plugin_notice(&mut self, notice: Notice, of: Option<String>, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(live) = self.live_mut() else { return };
        let card = Card { notice, of };
        let deadline = card.shows_for().map(|time| now + time);
        let pushed = live.plugin_views.notices.cards.push(card, deadline);
        self.wait_for_plugin_notices(cx);
        if pushed.dropped.is_some() {
            self.plugin_notice_went(cx);
        } else {
            self.redraw_plugin_layer(cx);
        }
    }

    /// Shows `message` for a while, with nothing to press.
    pub(in crate::ui) fn plugin_toast(&mut self, message: String, cx: &mut Context<Self>) {
        let deadline = cx.background_executor().now() + TOAST_SHOWN;
        let Some(live) = self.live_mut() else { return };
        (live.plugin_views.notices.toasts).push(message.into(), Some(deadline));
        self.wait_for_plugin_notices(cx);
        self.redraw_plugin_layer(cx);
    }

    /// Tells the person what went wrong with what a plugin asked: the plugin does not hear of it.
    pub(in crate::ui) fn plugin_notice_of(&mut self, why: String, tone: Tone, cx: &mut Context<Self>) {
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
            let mut shown = live.plugin_views.notices.cards.iter();
            shown.any(|(_, card)| card.of.is_none() && card.notice.message == why)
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

    /// Waits for the next of the notices and the toasts to go, in place of what was waited for.
    fn wait_for_plugin_notices(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(live) = self.live_mut() else { return };
        let notices = &mut live.plugin_views.notices;
        let next = [notices.cards.next_deadline(), notices.toasts.next_deadline()];
        notices.next = next.into_iter().flatten().min().map(|deadline| {
            cx.spawn(async move |root, cx| {
                let wait = deadline.saturating_duration_since(now);
                cx.background_executor().timer(wait).await;
                root.update(cx, |root, cx| {
                    let now = cx.background_executor().now();
                    root.end_plugin_notices(now, cx);
                })
                .ok();
            })
        });
    }

    /// Those whose time has come at `now` go, but for a notice with the focus, which has its whole time again.
    fn end_plugin_notices(&mut self, now: Instant, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let notices = &mut live.plugin_views.notices;
        let windows = cx.windows();
        let mut is_held = |id: &NoticeId| {
            (windows.iter()).any(|window| {
                let held = window.update(cx, |_, window, cx| notices.held.is_held(*id, window, cx));
                held.unwrap_or(false)
            })
        };
        let held: Vec<_> = notices.cards.due(now).filter(&mut is_held).collect();
        for id in held {
            notices.count_anew(id, now);
        }
        let toasts_went = !notices.toasts.expire(now).is_empty();
        let notices_went = !notices.cards.expire(now).is_empty();
        self.wait_for_plugin_notices(cx);
        if notices_went {
            self.plugin_notice_went(cx);
        } else if toasts_went {
            self.redraw_plugin_layer(cx);
        }
    }

    fn plugin_notice_went(&mut self, cx: &mut Context<Self>) {
        self.redraw_plugin_layer(cx);
        // The keys it may have had go back to the screen.
        cx.notify();
    }

    fn plugin_notice_event(&mut self, event: ToastEvent<NoticeId>, cx: &mut Context<Self>) {
        match event {
            ToastEvent::Action(id) => self.press_plugin_notice(id, cx),
            ToastEvent::Close(id) => self.close_plugin_notice(id, cx),
            ToastEvent::Pointed(id) => self.hold_plugin_notice(id, true, cx),
            ToastEvent::Left(id) => self.hold_plugin_notice(id, false, cx),
        }
    }

    fn hold_plugin_notice(&mut self, id: NoticeId, held: bool, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(live) = self.live_mut() else { return };
        let notices = &mut live.plugin_views.notices;
        if held {
            notices.cards.set_deadline(id, None);
        } else {
            notices.count_anew(id, now);
        }
        self.wait_for_plugin_notices(cx);
    }

    fn close_plugin_notice(&mut self, id: NoticeId, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.notices.cards.cancel(id);
        }
        self.wait_for_plugin_notices(cx);
        self.plugin_notice_went(cx);
    }

    /// The button of the notice `id`: its action is done in the view it is of, and it closes. While that cannot be told
    /// anything, it stays, and another says why, once.
    fn press_plugin_notice(&mut self, id: NoticeId, cx: &mut Context<Self>) {
        let card = self.live_mut().and_then(|live| live.plugin_views.notices.card(id));
        let asked = card.and_then(|card| Some((card.of.clone()?, card.notice.button.clone()?.action)));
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
        self.close_plugin_notice(id, cx);
        let Some((view, action, _)) = view else { return };
        let Some(live) = self.live_mut() else { return };
        live.plugin_views.notices.pressed += 1;
        let n = BY_BUTTON + live.plugin_views.notices.pressed;
        let event = json!({"action": action, "value": {"tag": "none"}});
        self.send_plugin_event(&view, n, event, cx);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
