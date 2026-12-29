// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The HTML in a reply (4rtofl/Gasho.Epic#1787): the pages an agent made, seen and used in a card where the reply has
//! their ticket, or in the panel beside the conversation. gasho-daemon draws them, as it does the page of the
//! IntegratedBrowser ([`super::browser_panel`]), and keeps them from the network. Gasho Canary's alone (docs/canary.md).
//!
//! `cards` keeps the cards of the session and the view each has; `card` draws them in the conversation, but the pages:
//! `page` draws those over the conversation, in a part of its own, for a frame not to draw the conversation again.
//! `panel` draws the panel. A page's words (its title, its source, the addresses it was kept from) are shown as they are
//! written, and are links to nothing.

mod card;
mod cards;
mod page;
mod panel;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::time::Duration;

use gasho_gpui::html::{Frame, Request, Selection};
use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, HubToClient};
use gpui::{ClipboardItem, Context, FocusHandle, ScrollHandle, Window, prelude::*};

use super::browser_panel::page::PageInput;
use super::browser_panel::select::Menu;
use super::browser_panel::{ANSWERED, COPIED_IN_PART, Host, NO_ANSWER, SETTLED, decode, hands, release_image};
use super::reply_visuals::JSON_COPIED_FOR;
use super::{Link, Live, Root, Screen, SidePanel, tab_stops, touch};
pub(super) use card::{in_reply, making};
pub(super) use cards::{Cards, Shared};
use cards::{Copied, Drawn, Key, Now};
pub(super) use page::{layer, render as render_pages};
pub(super) use panel::render as render_panel;

/// How long a part of the source is waited for (docs/reply-html.md).
const SOURCE_ANSWERED: Duration = Duration::from_secs(10);

/// Whether the pages are for this device: on one used by touch, the ticket is shown as it is written.
fn offered() -> bool {
    !touch::on()
}

/// Whether the replies of the open session have cards: gasho-daemon draws the pages, or is not there now.
pub(super) fn shown_in(live: &Live) -> bool {
    offered() && (live.open_session()).is_some_and(|(machine, _)| machine.can_html || !machine.connected)
}

pub(super) struct Html {
    /// Those of the session on the screen, which are its [`Detail`](super::Detail)'s.
    cards: Shared,
    /// What the platform's IME writes into.
    input: gpui::Entity<PageInput>,
    /// The panel, and what it is to give the keys as it is drawn next: its page.
    panel: FocusHandle,
    focus_side: bool,
    /// The panel takes the conversation's place.
    full: bool,
    window_hidden: bool,
    tabs_scroll: ScrollHandle,
}

impl Html {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let root = cx.weak_entity();
        Self {
            cards: Shared::default(),
            input: cx.new(|_| PageInput::new(root, Host::Html)),
            panel: cx.focus_handle(),
            focus_side: false,
            full: false,
            window_hidden: false,
            tabs_scroll: ScrollHandle::new(),
        }
    }

    pub(super) fn is_full(&self) -> bool {
        self.full
    }

    /// Whether a card is to be shown in the panel.
    pub(super) fn has_side(&self) -> bool {
        self.cards.borrow().side().is_some()
    }
}

impl Root {
    pub(super) fn html_shown(&self) -> bool {
        self.panel == SidePanel::Html && self.panel_session().is_some()
    }

    fn html_send(&self, request: Request) {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            // One lost with the connection ends with it ([`Self::html_disconnected`]).
            live.send(&ClientToHub::Html(request)).ok();
        }
    }

    /// What `f` does with the cards; then what came of it is sent, and drawn. It can be done as the window is drawn.
    fn with_html<R>(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Cards) -> R) -> R {
        let shared = self.html.cards.clone();
        let mut cards = shared.borrow_mut();
        let looks = cards.looks();
        let given = f(&mut cards);
        let (requests, images, redraw) = cards.take();
        let looks_other = cards.looks() != looks;
        drop(cards);
        for request in requests {
            self.html_send(request);
        }
        for image in images {
            release_image(image, cx);
        }
        if looks_other || redraw {
            let root = cx.entity();
            cx.defer(move |cx| {
                root.update(cx, |root, cx| {
                    if looks_other {
                        cx.notify();
                    }
                    root.html_changed(cx);
                });
            });
        }
        given
    }

    /// The pages are drawn again, apart from the rest of the window: the conversation is not.
    pub(super) fn html_changed(&self, cx: &mut Context<Self>) {
        self.parts.html_pages.update(cx, |_, cx| cx.notify());
        self.parts.html_panel.update(cx, |_, cx| cx.notify());
    }

    /// The cards are those of the session on the screen; what another had open is closed.
    fn follow_html_session(&mut self, cx: &mut Context<Self>) {
        let now = self.detail_ref().map(|detail| detail.html.clone());
        if now.as_ref().is_some_and(|now| Shared::ptr_eq(now, &self.html.cards)) {
            return;
        }
        self.with_html(cx, Cards::leave);
        self.html.cards = now.unwrap_or_default();
        if self.panel == SidePanel::Html {
            // As the window is drawn: the panel, whose card is gone, is closed after.
            let root = cx.entity();
            cx.defer(move |cx| root.update(cx, |root, cx| root.close_panel(cx)));
        }
    }

    /// As the window is drawn, once the conversation is laid out: opens the views that came to be seen, and tells
    /// gasho-daemon what is seen of the others.
    fn sync_html(&mut self, scale: f32, cx: &mut Context<Self>) {
        self.follow_html_session(cx);
        let Some(detail) = self.detail_ref() else { return };
        let (machine, session) = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
        let hidden = self.html.window_hidden || detail.viewing();
        let (mut can, mut offline) = (false, None);
        if let Screen::Connected(live) = &self.screen
            && let Some(known) = live.machines.list.iter().find(|known| known.id == machine)
        {
            let listed = known.sessions.iter().any(|s| s.session_id == session);
            can = offered() && matches!(live.link, Link::Online) && known.connected && known.can_html && listed;
            offline = (!known.connected).then(|| known.name.clone());
        }
        let laid = self.parts.conversation_laid() && !(self.html_shown() && self.html.full);
        let todo = self.with_html(cx, |cards| {
            cards.sync(&Now {
                machine: &machine,
                session: &session,
                can,
                offline,
                laid,
                hidden,
                scale,
            })
        });
        for key in todo.settle {
            let settled = key.clone();
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SETTLED).await;
                this.update(cx, |this, cx| this.with_html(cx, |cards| cards.settled(&settled)))
                    .ok();
            });
            self.html.cards.borrow_mut().settling(&key, task);
        }
        for (key, request) in todo.reads {
            self.wait_for_source(key, request, cx);
        }
    }

    /// The window came to be seen, or is no longer.
    pub(super) fn html_window_changed(&mut self, seen: bool, scale: f32, cx: &mut Context<Self>) {
        self.html.window_hidden = !seen;
        self.sync_html(scale, cx);
    }

    /// The connection to gasho-hub was lost.
    pub(super) fn html_disconnected(&mut self, cx: &mut Context<Self>) {
        self.with_html(cx, Cards::disconnected);
    }

    pub(super) fn html_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        match message {
            HubToClient::HtmlOpened(opened) => self.with_html(cx, |cards| cards.opened(opened)),
            HubToClient::HtmlState(state) => {
                if let Some((key, before)) = self.with_html(cx, |cards| cards.told(state)) {
                    self.keep_what_is_read(&key, before);
                }
            }
            HubToClient::HtmlFrame(frame) => {
                if let Some((key, frame)) = self.with_html(cx, |cards| cards.frame(frame)) {
                    self.decode_html(key, frame, cx);
                }
            }
            HubToClient::HtmlBlocked(blocked) => self.with_html(cx, |cards| cards.blocked(blocked)),
            HubToClient::HtmlFocus(focus) => self.with_html(cx, |cards| cards.focus(focus)),
            HubToClient::HtmlReveal(reveal) => self.with_html(cx, |cards| cards.revealed(reveal)),
            HubToClient::HtmlSelection(selection) => self.html_selection(selection, cx),
            HubToClient::HtmlSelect(select) => self.with_html(cx, |cards| cards.selects(select)),
            HubToClient::HtmlSource(source) => {
                let told = self.with_html(cx, |cards| cards.source(source));
                if let Some((key, copied)) = told.copied {
                    self.html_source_copied(&key, copied, cx);
                }
                if let Some((key, request)) = told.next {
                    self.wait_for_source(key, request, cx);
                }
            }
            HubToClient::HtmlClosed(closed) => self.with_html(cx, |cards| cards.closed(closed)),
            HubToClient::HtmlRefused(refused) => {
                let failed = self.with_html(cx, |cards| {
                    cards.refused(refused.view.as_deref(), refused.request_id.as_deref(), &refused.error)
                });
                // The rest is not what the person asked for by itself: what comes of it shows in the page.
                let asked = matches!(
                    refused.message.as_str(),
                    "html.page.select" | "html.reload" | "html.selection.get" | "html.select.choose"
                );
                if failed.is_some() || asked {
                    self.notice = Some(refused.error.into());
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    /// The card `key`, which showed its page `before` high, shows it another height: what is read under it stays where it
    /// is, and the end of the conversation at its end.
    fn keep_what_is_read(&mut self, key: &Key, before: f32) {
        let (by, laid, used) = {
            let cards = self.html.cards.borrow();
            let Some(card) = cards.get(key).filter(|_| cards.side() != Some(key)) else {
                return;
            };
            let Some(laid) = cards.laid(key) else { return };
            (card.shown_height() - before, laid, cards.active() == Some(key))
        };
        if by == 0. {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let paged = live.shown_turns().is_some();
        let Some(detail) = &mut live.detail else { return };
        if !paged && detail.near_end() {
            detail.scroll_to_bottom();
            return;
        }
        // The page used changes under the eyes: its top stays.
        let read_under = laid.bounds.bottom() <= laid.mask.top() || !used;
        if laid.bounds.top() < laid.mask.top() && read_under {
            let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
            let mut offset = scroll.offset();
            offset.y -= gpui::px(by);
            scroll.set_offset(offset);
        }
    }

    /// Decodes the frame off the window's thread, one at a time.
    fn decode_html(&mut self, key: Key, frame: Frame, cx: &mut Context<Self>) {
        let svg = cx.svg_renderer();
        let of = (frame.view.clone(), frame.page.clone(), frame.layout);
        let seq = frame.seq;
        let work = cx.background_executor().spawn(async move {
            let (_, image) = decode(&frame.mime, &frame.data, svg)?;
            Some(Drawn {
                image,
                seq,
                top: frame.top,
                css: (frame.css_width, frame.css_height),
                taken: false,
            })
        });
        let decoded = key.clone();
        let task = cx.spawn(async move |this, cx| {
            let drawn = work.await;
            this.update(cx, |this, cx| {
                let next = this.with_html(cx, |cards| cards.decoded(&decoded, (&of.0, &of.1, of.2), seq, drawn));
                if let Some(next) = next {
                    this.decode_html(decoded, next, cx);
                }
            })
            .ok();
        });
        self.html.cards.borrow_mut().decoding(&key, task);
    }

    fn wait_for_source(&mut self, key: Key, request: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SOURCE_ANSWERED).await;
            this.update(cx, |this, cx| {
                if let Some(failed) = this.with_html(cx, |cards| cards.source_late(&key, &request)) {
                    this.html_source_copied(&key, failed, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// 「HTML をコピー」.
    fn copy_html(&mut self, key: &Key, cx: &mut Context<Self>) {
        if let Some(copied) = self.with_html(cx, |cards| cards.copy_source(key)) {
            self.html_source_copied(key, copied, cx);
        }
    }

    fn html_source_copied(&mut self, key: &Key, copied: Copied, cx: &mut Context<Self>) {
        match copied {
            Copied::Text(text) => self.copy_code(&key.id("copy"), &text, JSON_COPIED_FOR, cx),
            Copied::Failed(error) => {
                self.notice = Some(i18n::text_with("browser-not-copied", [("error", error.into())]).into());
                cx.notify();
            }
        }
    }

    /// 「続きを見る」, or 「たたむ」: the card folded keeps its top on the screen.
    fn toggle_html(&mut self, key: &Key, cx: &mut Context<Self>) {
        let folds = self.with_html(cx, |cards| {
            cards.change(key).is_some_and(|card| {
                card.open = !card.open;
                !card.open
            })
        });
        if folds {
            self.show_top_of_html(key);
        }
    }

    /// Scrolls the conversation back to the top of the card's page, where that is over it.
    fn show_top_of_html(&mut self, key: &Key) {
        let laid = self.html.cards.borrow().laid(key);
        let (Some(laid), Screen::Connected(live)) = (laid, &self.screen) else {
            return;
        };
        let paged = live.shown_turns().is_some();
        let Some(detail) = &live.detail else { return };
        let over = laid.mask.top() - (laid.bounds.top() - gpui::px(card::BAR));
        if over > gpui::px(0.) {
            let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
            let mut offset = scroll.offset();
            offset.y += over;
            scroll.set_offset(offset);
        }
    }

    /// 「横のパネルで開く」.
    fn open_html_beside(&mut self, key: &Key, cx: &mut Context<Self>) {
        self.with_html(cx, |cards| cards.show_beside(Some(key.clone())));
        self.html.focus_side = true;
        self.show_top_of_html(key);
        self.open_panel(SidePanel::Html, cx);
    }

    /// The panel shows no HTML any more: the card has its page again, as it is.
    pub(super) fn html_left(&mut self, cx: &mut Context<Self>) {
        self.with_html(cx, |cards| {
            cards.show_beside(None);
            cards.activate(None);
        });
        self.html.full = false;
        self.html.focus_side = false;
    }

    fn toggle_html_full(&mut self, cx: &mut Context<Self>) {
        self.html.full = !self.html.full;
        cx.notify();
    }

    /// What of a page is to be brought into view is, once it is laid out: the conversation is moved to it.
    fn reveal_html(&mut self, cx: &mut Context<Self>) {
        let Some(bounds) = self.html.cards.borrow_mut().take_reveal() else {
            return;
        };
        let Screen::Connected(live) = &self.screen else { return };
        let paged = live.shown_turns().is_some();
        let Some(detail) = &live.detail else { return };
        let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
        let before = scroll.offset();
        tab_stops::reveal(bounds, [scroll]);
        if scroll.offset() != before {
            let conversation = self.parts.conversation.clone();
            cx.defer(move |cx| conversation.update(cx, |_, cx| cx.notify()));
        }
    }

    /// Asks for the text selected in the page, which goes into the clipboard; `cut`, it goes from the page then.
    fn copy_html_selection(&mut self, key: &Key, cut: bool, cx: &mut Context<Self>) {
        let Some(request) = self.with_html(cx, |cards| cards.copy_selection(key, cut)) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, cx| {
                if this.with_html(cx, |cards| cards.copied_selection(&request)).is_some() {
                    this.notice =
                        Some(i18n::text_with("browser-not-copied", [("error", i18n::text(NO_ANSWER).into())]).into());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn html_selection(&mut self, selection: Selection, cx: &mut Context<Self>) {
        let Some((key, copying)) = self.with_html(cx, |cards| cards.copied_selection(&selection.request_id)) else {
            return;
        };
        if let Some(error) = selection.error {
            self.notice = Some(error.into());
            cx.notify();
            return;
        }
        if selection.text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(selection.text));
        if selection.truncated {
            self.notice = Some(i18n::text(COPIED_IN_PART).into());
            cx.notify();
        } else if copying.cut && self.html_takes_text() {
            for input in hands::deletes() {
                self.html_input(&key, cx, |_| Some(input));
            }
        }
    }

    pub(super) fn with_html_select<R>(&mut self, f: impl FnOnce(&mut Menu) -> R) -> Option<R> {
        self.html.cards.borrow_mut().with_select(f)
    }

    pub(super) fn html_answer_select(&mut self, chosen: bool, cx: &mut Context<Self>) {
        self.with_html(cx, |cards| cards.answer_select(chosen));
    }

    /// Whether the keys go to a page.
    pub(super) fn html_page_focused(&self, window: &Window) -> bool {
        self.palette.is_none()
            && !self.modal_open()
            && self.detail_ref().is_none_or(|detail| !detail.viewing())
            && self.html.cards.borrow().is_focused(window)
    }

    /// Whether the keys are a page's or the panel's, asked as the window is drawn.
    pub(super) fn html_keeps_focus(&self, window: &Window, cx: &gpui::App) -> bool {
        self.html_page_focused(window)
            || self.html_shown() && (self.html.focus_side || self.html.panel.contains_focused(window, cx))
    }
}
