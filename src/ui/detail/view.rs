// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversation of the open session as a view of its own, shown as a whole: where it has its turns, their pages are
//! another ([`SessionPagesView`](super::super::session_pages::view::SessionPagesView)). It is drawn from gpui's cache
//! where the message box lays it out, and again once what it is drawn from changes ([`ConversationKey`]).
//!
//! What lasts as long as the session is open (its entries, how far it is scrolled, what is folded, the row the older
//! entries leave in its place) is the open session's ([`Detail`](super::super::Detail)). The Chat page and the
//! Reactions' draw their conversations themselves.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::github_refs::{Reading, RefCache};
use gasho_gpui::store::conversation;
use gasho_gpui::usage::now_ms;
use gasho_gpui::working::Working;
use gpui::{
    AnyElement, App, Canvas, Context, Empty, MouseButton, Pixels, Render, RenderImage, RenderOnce, Task, WeakEntity,
    Window, canvas, div, prelude::*, px,
};

use super::super::clock::Clock;
use super::super::session_pages::PageKey;
use super::super::{Detail, Live, PendingState, Popover, Root, Route, Screen, reply_card, trial};
use super::rows_in_view::{HighBy, InPart};
use super::{Files, Layout, TranscriptLook, Version, files_drawn, hit_above, render_transcript_area, under_composer};

pub(in crate::ui) struct TranscriptView {
    root: WeakEntity<Root>,
    drawn: Drawing,
    /// The work going on, drawn over the conversation where it lays it out.
    pub(in crate::ui) working: Option<Working>,
    /// Waits for the next second of it, while it says how long it has been going on.
    pub(in crate::ui) working_tick: Option<Task<()>>,
}

impl TranscriptView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>) -> Self {
        Self {
            root,
            drawn: Drawing::default(),
            working: None,
            working_tick: None,
        }
    }
}

impl Render for TranscriptView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(_cx.entity_id());
        Conversation(self.root.clone())
    }
}

/// What a view of the conversation was last told to be drawn from, and what draws it again as time goes on.
#[derive(Default)]
pub(in crate::ui) struct Drawing {
    key: Option<ConversationKey>,
    /// Draws it again once a time it shows reads otherwise.
    clock: Option<Task<()>>,
}

/// A view that draws the conversation: as a whole, or a turn at a time.
pub(in crate::ui) trait DrawsConversation: Sized + 'static {
    fn drawing(&mut self) -> &mut Drawing;

    /// Draws it again if `key`, what it is drawn from, changed.
    fn follow(&mut self, key: Option<ConversationKey>, cx: &mut Context<Self>) {
        let drawing = self.drawing();
        if drawing.key != key {
            drawing.key = key;
            cx.notify();
        }
    }

    /// Draws it again at `at` (in ms since the epoch), once a time it shows reads otherwise.
    fn redraw_at(&mut self, at: f64, cx: &mut Context<Self>) {
        self.drawing().clock = at.is_finite().then(|| {
            let wait = Duration::from_millis((at - now_ms()).max(0.) as u64);
            cx.spawn(async move |view, cx| {
                cx.background_executor().timer(wait).await;
                view.update(cx, |_, cx| cx.notify()).ok();
            })
        });
    }
}

impl DrawsConversation for TranscriptView {
    fn drawing(&mut self) -> &mut Drawing {
        &mut self.drawn
    }
}

/// The conversation shown, made once its view is no longer being updated: [`Root`], which makes it, updates the view.
#[derive(IntoElement)]
pub(in crate::ui) struct Conversation(pub(in crate::ui) WeakEntity<Root>);

impl RenderOnce for Conversation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0
            .update(cx, |root, cx| root.draw_conversation(window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// What the conversation is drawn from, besides the times it shows: once it changes, the conversation is drawn again.
#[derive(PartialEq)]
pub(in crate::ui) struct ConversationKey {
    detail: u64,
    revision: u64,
    start: u64,
    entries: usize,
    loaded: bool,
    /// Which page is awaited, or why one could not be read.
    loading: conversation::Reading,
    toggled: u64,
    media: u64,
    copied: Option<String>,
    saving: Option<String>,
    scrolled: u64,
    /// Of each input sent and not in the transcript yet: its `requestId`, its state, and whether it was typed in
    /// while the session worked.
    pending: Vec<(String, PendingState, bool)>,
    chat_text_size: u16,
    sent_prompts: bool,
    /// An image or a file is open over the window: the button of the messages sent is not drawn.
    viewing: bool,
    sent_highlight: Option<usize>,
    composer_height: Pixels,
    files: Files,
    /// The work going on, laid out under the transcript: whether it says how long it has been going on or how many
    /// tokens it wrote, and whether it says its tool. What it says is drawn over it.
    working: Option<(bool, bool)>,
    /// What the numbers of issues in its replies are of, and what was read of them.
    reading: Reading,
    cwd: Option<String>,
    github_refs: Kept<RefCache>,
    ref_avatars: Kept<HashMap<String, Arc<RenderImage>>>,
    /// What the page shown is drawn from besides, where the turns are shown a page at a time.
    page: Option<PageKey>,
    /// What the cards of Claude's replies say of the session, and what they keep of their own.
    cards: Option<reply_card::CardsOf>,
    reply_cards: u64,
    /// How much of its top is under the header.
    covered: f32,
    under_panel: bool,
}

/// A value kept as it was: `Rc::make_mut` makes another to change it while this is kept.
pub(super) struct Kept<T>(pub(super) Rc<T>);

impl<T> PartialEq for Kept<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Goes after the conversation shown whole, which is laid out by then: the message box is drawn again as its button to
/// the latest message comes or goes, and not as the conversation is scrolled.
fn follow_to_latest(cx: &Context<Root>) -> Canvas<()> {
    let root = cx.entity().downgrade();
    canvas(
        move |_, _, cx| {
            let stale = root.read_with(cx, |root, _| {
                (root.detail_ref()).is_some_and(|detail| detail.to_latest_drawn.get() == detail.near_end())
            });
            if stale.unwrap_or(false) {
                cx.defer(move |cx| {
                    root.update(cx, |root, cx| root.composer_shows(cx)).ok();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

impl Root {
    fn conversation_key(&self, cx: &App) -> Option<ConversationKey> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live
            .detail
            .as_ref()
            .filter(|_| matches!(live.route, Route::Session { .. }))?;
        let transcript = detail.transcript();
        let pending = self
            .pending_inputs
            .iter()
            .find(|((machine, session_id), _)| transcript.is_for(machine, session_id))
            .map_or_else(Vec::new, |(_, list)| {
                list.iter()
                    .map(|p| (p.request_id.clone(), p.state, p.while_working))
                    .collect()
            });
        Some(ConversationKey {
            detail: detail.id,
            revision: transcript.revision,
            start: transcript.start,
            entries: transcript.entries.len(),
            loaded: transcript.loaded,
            loading: detail.conversation.reading().clone(),
            toggled: detail.toggled.version(),
            media: detail.media.version(),
            copied: detail.copied.clone(),
            saving: detail.saving_file.as_ref().map(|(_, path)| path.clone()),
            scrolled: detail.scrolled,
            pending,
            chat_text_size: self.chat_text_size,
            sent_prompts: self.popover == Some(Popover::SentPrompts),
            viewing: detail.viewing(),
            sent_highlight: detail.sent_highlight,
            composer_height: detail.composer_height,
            files: Files {
                narrow: self.sidebar.narrow,
                ..Files::of(live)
            },
            working: self
                .shown_working()
                .map(|work| (work.started_at.is_some() || work.tokens.is_some(), work.tool.is_some())),
            reading: detail.reading.clone(),
            cwd: detail.cwd.clone(),
            github_refs: Kept(detail.github_refs.clone()),
            ref_avatars: Kept(detail.ref_avatars.clone()),
            page: live.page_key(),
            cards: reply_card::cards_of(live),
            reply_cards: detail.reply_cards.version(),
            covered: trial::header_over_conversation(self),
            under_panel: trial::panel_over_conversation(self, cx),
        })
    }

    /// Has the conversation drawn again if what it is drawn from changed, and not [`Root`].
    pub(in crate::ui) fn conversation_changed(&mut self, cx: &mut App) {
        let key = self.conversation_key(cx);
        if key.is_none() {
            // No conversation is drawn: its images are not kept for the layer.
            self.parts.conversation_drawn();
        }
        if key.as_ref().is_some_and(|key| key.page.is_some()) {
            self.pages_view.update(cx, |view, cx| view.follow(key, cx));
        } else {
            self.transcript_view.update(cx, |view, cx| view.follow(key, cx));
        }
    }

    /// What the conversation alone shows changed: the view that draws it is drawn again, and not [`Root`]. The Chat
    /// page and the Reactions' draw it with the message box, and [`Root`] has the one of a subtask in the panel drawn.
    pub(in crate::ui) fn conversation_shows(&mut self, cx: &mut Context<Self>) {
        if trial::Conversation::now().in_panel() {
            cx.notify();
        } else if matches!(&self.screen, Screen::Connected(live) if matches!(live.route, Route::Session { .. })) {
            self.conversation_changed(cx);
        } else {
            self.composer_shows(cx);
        }
    }

    /// The rows of the conversation that this drawing of it leaves out: none where it is to be drawn whole, as while more
    /// is picked than what is in view, or the keys go through it.
    fn rows_left_out(
        &self,
        live: &Live,
        detail: &Detail,
        look: &TranscriptLook<'_>,
        window: &Window,
        cx: &App,
    ) -> Option<InPart> {
        let transcript = detail.transcript();
        let files = files_drawn(live, detail, look);
        let by = HighBy {
            version: Version::of(transcript),
            layout: Layout {
                cards: look.cards.is_some(),
                at_work: files.at_work,
            },
            toggled: detail.toggled.version(),
            media: detail.media.version(),
            reply_cards: detail.reply_cards.version(),
            copied: detail.copied.clone(),
            chat_text_size: look.chat_text_size,
            files,
            reading: detail.reading.clone(),
            cwd: detail.cwd.clone(),
            github_refs: Kept(detail.github_refs.clone()),
            ref_avatars: Kept(detail.ref_avatars.clone()),
            cards: (look.cards.as_ref()).map(|cards| (cards.model.clone(), cards.speaker.clone(), cards.agent.clone())),
            room: self.parts.conversation_room(),
            window: window.viewport_size(),
            rem: window.rem_size(),
            scale_factor: window.scale_factor(),
        };
        let focused = (detail.stops.focused_stop(window)).or_else(|| self.marked_focused(detail, window, cx));
        let by_key = focused.is_some() && window.last_input_was_keyboard();
        let whole = by_key || detail.text_picks.picked() || window.is_a11y_active();
        let mut held = detail.text_picks.held_at();
        held.extend(focused.map(|stop| stop.bounds().center().y));
        let now = cx.background_executor().now();
        (detail.row_heights).drawing(by, whole, &held, &detail.scroll, now)
    }

    /// The conversation as a whole or the page of its turns, in the room its view has.
    fn draw_conversation(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.parts.conversation_drawn();
        let Screen::Connected(live) = &self.screen else {
            return Empty.into_any_element();
        };
        let Some(detail) = &live.detail else {
            return Empty.into_any_element();
        };
        let key = (
            detail.transcript().machine.clone(),
            detail.transcript().session_id.clone(),
        );
        let mut look = TranscriptLook {
            popover: self.popover,
            chat_text_size: self.chat_text_size,
            pending: self.pending_inputs.get(&key).map_or(&[][..], Vec::as_slice),
            working: self
                .transcript_view
                .read(cx)
                .working
                .as_ref()
                .map(|work| (work, self.parts.working_slot())),
            pages: true,
            narrow: self.sidebar.narrow,
            window_height: px(self.sidebar.window_height),
            layer: Some(self.parts.conversation_layer()),
            cards: reply_card::cards_of(live),
            wide: self.laid_out_in(window).width >= px(reply_card::WIDE),
            ends: trial::conversation_ends(self),
            covered: trial::header_over_conversation(self),
            under_panel: trial::panel_over_conversation(self, cx),
            in_part: None,
            // Its pages are drawn one at a time.
            by_rows: live.pages().is_none(),
        };
        if look.by_rows {
            look.in_part = self.rows_left_out(live, detail, &look, window, cx);
        } else {
            detail.row_heights.forget();
        }
        if look.in_part.is_some() {
            detail.text_picks.forget_drawn_in_part();
        } else {
            // What the rows left out were drawn from is kept until all are drawn again.
            detail.transcript_cache.hold();
            detail.text_picks.forget_drawn();
        }
        let clock = Clock::new(now_ms());
        let area = render_transcript_area(live, detail, &look, &clock, cx);
        let conversation = div()
            .debug_selector(|| "conversation".into())
            .size_full()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, cx.listener(Root::press_text))
            .on_mouse_up(MouseButton::Left, cx.listener(Root::release_text))
            .on_mouse_down_out(cx.listener(Root::press_out_of_text))
            .child(area)
            .when(live.shown_turns().is_none(), |b| b.child(follow_to_latest(cx)));
        // The pages go on under the message box's top corners, which takes the pointer there.
        let under = under_composer(live);
        self.parts.conversation_ends_under(px(under));
        let drawn = hit_above(conversation.into_any_element(), under);
        let at = clock.changes.get();
        if live.shown_turns().is_some() {
            self.pages_view.update(cx, |view, cx| view.redraw_at(at, cx));
        } else {
            self.transcript_view.update(cx, |view, cx| view.redraw_at(at, cx));
        }
        drawn
    }
}
