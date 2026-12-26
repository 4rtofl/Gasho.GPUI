// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views of plugins at the end of the latest reply's card and of the open session's conversation in Gasho Canary
//! (4rtofl/Gasho.GPUI#844), as gasho-web's `PluginReplyCardEnd` and `PluginConversationEnd` (`plugins/parts.tsx`). They
//! are drawn in the conversation, as high as what they show, and take no room while there is nothing in them. A
//! conversation at its end stays there as they grow; a page, read from its top, follows them only where they put its
//! end, in sight until then, out of it ([`ConversationEnds::follow_page`]).
//!
//! The view of a reply is of that one alone: as another reply comes, it closes, and one of the new reply's own opens.
//! It is known by the message the reply answers, which stays as the reply is written.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gasho_gpui::plugin_views::{Contributed, ViewFor, ViewKey, ViewOpen, contributed, latest_reply, slot};
use gpui::{App, Canvas, Context, Div, Entity, Pixels, ScrollHandle, canvas, div, point, prelude::*, px};

use super::super::{Live, Root, Route};
use super::panels::drawn_on;
use super::view::{PluginView, fitted};
use super::{Screen, Views};

/// The slots of the views in the conversation, which itself says over the message box that its working server is
/// offline.
pub(super) const IN_CONVERSATION: [&str; 2] = ["reply-card-end", "conversation-end"];

/// Their keys in gasho-plugin.json `wasm.contributes`.
const REPLY: &str = "replyCardEnd";
const CONVERSATION: &str = "conversationEnd";

/// What the latest reply is read from, and what the views are scrolled in.
#[derive(Clone, Copy, PartialEq)]
struct Read {
    detail: u64,
    revision: u64,
    start: u64,
    entries: usize,
    turns: usize,
    /// The conversation shows a page at a time.
    paged: bool,
}

/// What the open conversation has at its ends.
#[derive(PartialEq)]
struct Wanted {
    read: Read,
    /// None of a plugin's follows a reply: it is not looked for.
    reply: Vec<Contributed>,
    conversation: Vec<Contributed>,
}

/// The views open.
#[derive(Default)]
pub(super) struct Ends {
    wanted: Option<Wanted>,
    open: ConversationEnds,
}

/// The views at the end of the latest reply and of the conversation, which what draws them is given: [`Root`] is not to
/// be read while it draws.
#[derive(Clone, Default)]
pub(in crate::ui) struct ConversationEnds {
    reply: Vec<Entity<PluginView>>,
    conversation: Vec<Entity<PluginView>>,
    /// How high they are on the page being laid out, with what sets them apart.
    rooms: [Rc<Cell<Pixels>>; 2],
    /// The latest page, as it was laid out last.
    page: Rc<RefCell<Option<Page>>>,
}

/// The latest page as it was laid out.
struct Page {
    turn: String,
    /// How high the views on it were.
    room: Pixels,
    /// How far it scrolled.
    most: Pixels,
}

impl ConversationEnds {
    fn all(&self) -> impl Iterator<Item = &Entity<PluginView>> {
        self.reply.iter().chain(&self.conversation)
    }

    pub(in crate::ui) fn of_reply(&self, apart: impl FnOnce(Div) -> Div, cx: &App) -> Option<Div> {
        shown(&self.reply, "reply-card-end", &self.rooms[0], apart, cx)
    }

    pub(in crate::ui) fn of_conversation(&self, apart: impl FnOnce(Div) -> Div, cx: &App) -> Option<Div> {
        shown(&self.conversation, "conversation-end", &self.rooms[1], apart, cx)
    }

    /// Goes after the latest page, that of `turn`, which `scroll` scrolls (none while another page shows): once that is
    /// laid out, it is scrolled to its end if the views on it grew and put that out of sight. What the reply grew by
    /// scrolls nothing, nor does a page laid out for the first time.
    pub(in crate::ui) fn follow_page(&self, turn: Option<String>, scroll: &ScrollHandle) -> Canvas<()> {
        let (rooms, page, scroll) = (self.rooms.clone(), self.page.clone(), scroll.clone());
        canvas(
            move |_, window, cx| {
                // One that is not drawn next has none.
                let room = rooms.iter().fold(px(0.), |sum, room| sum + room.take());
                let most = scroll.max_offset().y;
                let now = turn.map(|turn| Page { turn, room, most });
                let before = page.replace(now);
                let page = page.borrow();
                let Some((before, now)) = before
                    .zip(page.as_ref())
                    .filter(|(before, now)| before.turn == now.turn)
                else {
                    return;
                };
                let grown = now.room - before.room;
                // Where its end was, but for the views: further down if the reply grew too.
                let end = before.most.max(now.most - grown);
                let offset = scroll.offset();
                if grown > px(0.) && -offset.y < now.most && -offset.y + px(1.) >= end {
                    scroll.set_offset(point(offset.x, -now.most));
                    // The page is placed already.
                    let view = window.current_view();
                    window.defer(cx, move |_, cx| cx.notify(view));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }
}

/// Those of `views` with something in them, one under another, set `apart` from what is before them; none without one.
/// `room` is how high that is, once it is laid out.
fn shown(
    views: &[Entity<PluginView>],
    id: &'static str,
    room: &Rc<Cell<Pixels>>,
    apart: impl FnOnce(Div) -> Div,
    cx: &App,
) -> Option<Div> {
    let mut views = views.iter().filter(|view| view.read(cx).shows()).peekable();
    views.peek()?;
    let column = div().debug_selector(move || id.into()).w_full().flex().flex_col();
    let column = apart(column.gap_3().children(views.map(|view| fitted(view, cx))));
    let room = room.clone();
    // Its margin too, which its own bounds leave out.
    let measured = canvas(move |bounds, _, _| room.set(bounds.size.height), |_, (), _, _| {});
    let whole = div().relative().w_full().flex().flex_col();
    Some(whole.child(column).child(measured.absolute().inset_0()))
}

impl Ends {
    pub(super) fn has(&self, view: &Entity<PluginView>) -> bool {
        self.open.all().any(|open| open == view)
    }
}

impl Views {
    pub(in crate::ui) fn conversation_ends(&self) -> ConversationEnds {
        self.ends.open.clone()
    }
}

/// What the open session's conversation has at its ends, and that session: none while no plugin has anything for it.
fn wanted(live: &Live) -> Option<(Wanted, ViewFor)> {
    let detail = (live.detail.as_ref()).filter(|_| matches!(live.route, Route::Session { .. }))?;
    let (machine, session) = live.open_session()?;
    let of = |place: &str| -> Vec<Contributed> {
        (contributed(&live.machines.plugins, place, true).into_iter())
            .filter(|item| drawn_on(live, item, &machine.id))
            .collect()
    };
    let (reply, conversation) = (of(REPLY), of(CONVERSATION));
    if reply.is_empty() && conversation.is_empty() {
        return None;
    }
    let transcript = &detail.transcript;
    let read = Read {
        detail: detail.id,
        revision: transcript.revision,
        start: transcript.start,
        entries: transcript.entries.len(),
        turns: transcript.turns.as_ref().map_or(0, Vec::len),
        paged: live.shown_turns().is_some(),
    };
    let session = ViewFor::Session {
        machine: machine.id.clone(),
        session_id: session.session_id.clone(),
    };
    Some((
        Wanted {
            read,
            reply,
            conversation,
        },
        session,
    ))
}

impl Root {
    /// The screen changed: the views at the ends are those of the conversation open, and of its latest reply.
    pub(in crate::ui) fn follow_conversation_ends(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let (wanted, session) = wanted(live).unzip();
        let ends = &mut live.plugin_views.ends;
        if ends.wanted == wanted {
            return;
        }
        let read = ends.wanted.take().map(|wanted| wanted.read);
        let before = std::mem::take(&mut ends.open);
        let mut open = ConversationEnds::default();
        if let (Some(read), Some(wanted)) = (read, &wanted)
            && (read.detail, read.paged) == (wanted.read.detail, wanted.read.paged)
        {
            open.rooms = before.rooms.clone();
            open.page = before.page.clone();
        }
        if let (Some(wanted), Some(session)) = (&wanted, session) {
            let detail = live.detail.as_ref();
            let turn = (detail.filter(|_| !wanted.reply.is_empty())).and_then(|detail| {
                let transcript = &detail.transcript;
                latest_reply(&transcript.entries, transcript.turns.as_deref())
            });
            if let Some(turn) = turn {
                let of = ViewOpen {
                    slot: slot(REPLY).unwrap_or_default().into(),
                    view_for: session.clone(),
                    turn: Some(turn),
                    ..ViewOpen::default()
                };
                open.reply = self.open_ends(&wanted.reply, &of, &before, cx);
            }
            let of = ViewOpen {
                slot: slot(CONVERSATION).unwrap_or_default().into(),
                view_for: session,
                ..ViewOpen::default()
            };
            open.conversation = self.open_ends(&wanted.conversation, &of, &before, cx);
        }
        let closed: Vec<String> = (before.all())
            .filter(|view| !open.all().any(|kept| kept == *view))
            .map(|view| view.read(cx).instance.clone())
            .collect();
        for instance in closed {
            self.close_plugin_view(&instance, cx);
        }
        if let Some(live) = self.live_mut() {
            live.plugin_views.ends = Ends { wanted, open };
        }
        self.parts.conversation.update(cx, |_, cx| cx.notify());
    }

    /// The views of `items`, opened with `open`: those of `before` that are the same go on.
    fn open_ends(
        &mut self,
        items: &[Contributed],
        open: &ViewOpen,
        before: &ConversationEnds,
        cx: &mut Context<Self>,
    ) -> Vec<Entity<PluginView>> {
        let mut views = Vec::new();
        for item in items {
            let mut of = open.clone();
            of.id.clone_from(&item.contribution.id);
            let key = ViewKey::new(&item.plugin, &of);
            // Changed in its plugin's new version, it is another view.
            let changed = (before.all().map(|view| view.read(cx)))
                .find(|view| view.key == key && view.item != *item)
                .map(|view| view.instance.clone());
            if let Some(instance) = changed {
                self.close_plugin_view(&instance, cx);
            }
            let Some(view) = self.open_plugin_view(item, of, cx) else {
                continue;
            };
            if let Some(detail) = self.detail_ref() {
                let paged = matches!(&self.screen, Screen::Connected(live) if live.shown_turns().is_some());
                let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
                view.update(cx, |view, _| view.scroll_with(scroll));
            }
            views.push(view);
        }
        views
    }

    /// What `view` shows changed, or why it shows nothing: what has no room for one that shows nothing is drawn again.
    pub(super) fn plugin_view_shows(&mut self, view: &Entity<PluginView>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let mut tiles = live.plugin_views.pages.tiles.values().flatten();
        if tiles.any(|tile| tile.views.iter().any(|(_, of)| of == view)) || live.plugin_views.added.has(view) {
            cx.notify();
        }
        if self.live_mut().is_some_and(|live| live.plugin_views.pages.names(view)) {
            self.redraw_plugin_layer(cx);
        }
        self.follow_end_of(view, cx);
    }

    /// `view`, if it is at an end of the conversation, is higher or lower than it was, or is about to be: the
    /// conversation stays at its end if it was there. A page sees to that as it is laid out
    /// ([`ConversationEnds::follow_page`]).
    pub(super) fn follow_end_of(&mut self, view: &Entity<PluginView>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        if !live.plugin_views.ends.open.all().any(|end| end == view) {
            return;
        }
        let paged = live.shown_turns().is_some();
        let Some(detail) = live.detail.as_mut() else { return };
        if !paged && detail.near_end() {
            detail.scroll_to_bottom();
        }
        self.parts.conversation.update(cx, |_, cx| cx.notify());
    }
}
