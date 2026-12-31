// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The message box as a view of its own, as the sidebar is ([`super::super::sidebar::SidebarView`]): it keeps what is
//! typed in it and what is kept of it by session, and is drawn from gpui's cache where [`Root`] lays it out. It lays
//! out the conversation's room over it too, which its height decides, and
//! [`Shell`](super::super::parts::Shell) draws the conversation there.
//!
//! What is attached and picked for the next message is the open session's ([`Detail`]), and the messages the
//! conversation shows as sent are [`Root`]'s. The Chat page draws the box itself, in its own view.

use std::collections::HashMap;

use gasho_gpui::emoji;
use gasho_gpui::prompt_history::PromptHistory;
use gpui::{AnyElement, App, Context, Empty, Entity, Render, RenderOnce, WeakEntity, Window, div, prelude::*};

use super::super::detail::{self, BoxView};
use super::super::input::{Placeholder, TextInput};
use super::super::parts::BoxLayers;
use super::super::toolbar_keys::{ListKeys, ToolbarFocus};
use super::super::{Detail, Draft, INPUT, Live, Picks, Root, Route, Screen, Sending, Unsent, reactions};

/// A session: its working server and its ID.
type Key = (String, String);

pub(in crate::ui) struct ComposerView {
    root: WeakEntity<Root>,
    /// Where the message is typed.
    pub(in crate::ui) input: Entity<TextInput>,
    /// The buttons of the toolbar that take the focus.
    pub(in crate::ui) toolbar_focus: ToolbarFocus,
    /// The open model list's or effort menu's row lit, and the letters typed in it.
    pub(in crate::ui) list_keys: ListKeys,
    /// What followed the "/" when it was last looked at, in whichever session was open: the skills are read again as a
    /// "/" is begun.
    pub(in crate::ui) slash_query: Option<String>,
    /// The ":" and name typed before the cursor, found as the text changed (see [`Root::sync_emoji`]).
    pub(in crate::ui) emoji_typed: Option<emoji::Query>,
    /// The emoji [`Self::emoji_typed`] could be, found with it.
    pub(in crate::ui) emoji_found: Vec<emoji::Match>,
    /// The text, and whether the IME was converting in it, when the ":" list last looked.
    pub(in crate::ui) emoji_seen: (String, bool),
    /// What was written (and attached) for each session left with it.
    pub(in crate::ui) drafts: HashMap<Key, Draft>,
    /// What was picked for each session left with it, kept while Gasho is open (gasho-web's `usePicks`,
    /// `lib/drafts.ts`).
    pub(in crate::ui) kept_picks: HashMap<Key, Picks>,
    /// In-flight `session.input` requests, surviving tab switches: several may be for one session.
    pub(in crate::ui) sending_inputs: Vec<Sending>,
    /// The inputs of each session whose results were lost with the connection, oldest first.
    pub(in crate::ui) unsent: HashMap<Key, Vec<Unsent>>,
    /// Sent prompt history per session, recalled with ↑/↓.
    pub(in crate::ui) prompt_histories: HashMap<Key, PromptHistory>,
}

impl ComposerView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            input: cx.new(|cx| {
                TextInput::new(true, "", Placeholder::Text(placeholder), cx)
                    .prompt()
                    .tab_stop()
            }),
            toolbar_focus: ToolbarFocus::new(cx),
            list_keys: ListKeys::default(),
            slash_query: None,
            emoji_typed: None,
            emoji_found: Vec::new(),
            emoji_seen: (String::new(), false),
            drafts: HashMap::new(),
            kept_picks: HashMap::new(),
            sending_inputs: Vec::new(),
            unsent: HashMap::new(),
            prompt_histories: HashMap::new(),
        }
    }

    /// Forgets what is kept of every session: they are another server's.
    pub(in crate::ui) fn forget_kept(&mut self) {
        self.drafts.clear();
        self.kept_picks.clear();
        self.sending_inputs.clear();
        self.unsent.clear();
        self.prompt_histories.clear();
    }

    /// Forgets what is kept of the session `key`, which was removed.
    pub(in crate::ui) fn forget_session(&mut self, key: &Key) {
        self.drafts.remove(key);
        self.kept_picks.remove(key);
        self.sending_inputs.retain(|sending| sending.key != *key);
        self.unsent.remove(key);
        self.prompt_histories.remove(key);
    }

    /// The session `from` goes on as `to` (`/clear`): so does what is kept of it.
    pub(in crate::ui) fn session_changed(&mut self, from: &Key, to: &Key) {
        if let Some(draft) = self.drafts.remove(from) {
            self.drafts.insert(to.clone(), draft);
        }
        if let Some(picks) = self.kept_picks.remove(from) {
            self.kept_picks.insert(to.clone(), picks);
        }
        if let Some(history) = self.prompt_histories.remove(from) {
            self.prompt_histories.insert(to.clone(), history);
        }
        for sending in self.sending_inputs.iter_mut().filter(|s| s.key == *from) {
            sending.key = to.clone();
            sending.after = 0;
        }
        if let Some(mut list) = self.unsent.remove(from) {
            // Looked for in the new conversation from its first entry.
            for unsent in &mut list {
                unsent.after = 0;
            }
            self.unsent.entry(to.clone()).or_default().extend(list);
        }
    }

    /// `text` was sent to the session `key`: ↑ recalls it.
    pub(in crate::ui) fn remember(&mut self, key: Key, text: &str) {
        let history = self.prompt_histories.entry(key).or_default();
        history.on_edit();
        history.push(text);
    }
}

impl Render for ComposerView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(_cx.entity_id());
        Drawn(self.root.clone())
    }
}

/// What the view draws, made once the view is no longer being updated: what [`Root`] makes it from reads the view.
#[derive(IntoElement)]
struct Drawn(WeakEntity<Root>);

impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0
            .update(cx, |root, cx| root.draw_composer(window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// What the message box shows apart from the open session's state, where it differs by the screen it is on.
pub(in crate::ui) struct Placed<'a> {
    pub(in crate::ui) layers: BoxLayers<'a>,
    /// The turns are shown a page at a time.
    pub(in crate::ui) pages: bool,
    /// The window is at least 640px wide (Tailwind's `sm:`).
    pub(in crate::ui) wide: bool,
    /// The "/" list shows, should there be something in it.
    pub(in crate::ui) slash: bool,
    /// So does the ":" list.
    pub(in crate::ui) emoji: bool,
    pub(in crate::ui) focus_within: bool,
}

impl Root {
    /// The field of the message box.
    pub(in crate::ui) fn message_box(&self, cx: &App) -> Entity<TextInput> {
        self.composer.read(cx).input.clone()
    }

    /// What the message box alone shows changed: the view that draws it is drawn again, and not [`Root`].
    pub(in crate::ui) fn composer_shows(&self, cx: &mut App) {
        if self.chat_stops(cx).is_some() {
            App::notify(cx, self.just_chat.entity_id());
            return;
        }
        App::notify(cx, self.composer.entity_id());
    }

    /// Changes what the message box keeps: it is not drawn again for it ([`Self::composer_shows`]).
    pub(in crate::ui) fn update_composer<T>(&self, cx: &mut App, change: impl FnOnce(&mut ComposerView) -> T) -> T {
        self.composer.update(cx, |composer, _| change(composer))
    }

    /// What the message box shows of the open session's `detail`, `placed` on its screen.
    pub(in crate::ui) fn box_view<'a>(&'a self, detail: &Detail, placed: Placed<'a>, cx: &'a App) -> BoxView<'a> {
        let composer = self.composer.read(cx);
        let key = (
            detail.transcript().machine.clone(),
            detail.transcript().session_id.clone(),
        );
        BoxView {
            narrow: self.sidebar.narrow,
            popover: self.popover,
            slash: self.slash_matches(cx).filter(|_| placed.slash),
            emoji: self
                .emoji_matches(cx)
                .zip(composer.emoji_typed.as_ref().map(|typed| typed.name.len()))
                .filter(|_| placed.emoji),
            pending: self.pending_inputs.get(&key).map_or(&[][..], Vec::as_slice),
            unsent: self.unsent_view(detail, cx).filter(|_| placed.pages),
            page_query: placed.pages.then(|| self.pages_view.read(cx).query.clone()),
            layers: placed.layers,
            wide: placed.wide,
            tall: gpui::px(self.sidebar.window_height),
            toolbar: &composer.toolbar_focus,
            list_active: composer.list_keys.active,
            list_scroll: &composer.list_keys.scroll,
            plus: self.plus_items(),
            focus_within: placed.focus_within,
        }
    }

    fn draw_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.parts.composer_drawn();
        // Here too, as what is typed draws the box alone.
        self.sync_slash(cx);
        self.sync_placeholder(cx);
        let cx = &*cx;
        let Screen::Connected(live) = &self.screen else {
            return Empty.into_any_element();
        };
        let Some(detail) = &live.detail else {
            return Empty.into_any_element();
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.conversation_and_box(live, detail, window, cx))
            .into_any_element()
    }

    /// The room of the conversation of the session's screen, or that of a Reaction itself, and the message box.
    fn conversation_and_box(&self, live: &Live, detail: &Detail, window: &Window, cx: &Context<Self>) -> AnyElement {
        let wide = super::super::touch::room(window).width >= gpui::px(super::super::reply_card::WIDE);
        let reaction = live.route == Route::Automations;
        // The lists show while the box has the focus: a click elsewhere puts them away until it is back.
        let typing = !detail.left_box && self.focus(INPUT, cx).is_focused(window);
        let placed = Placed {
            layers: self.parts.composer_layers(),
            pages: true,
            wide,
            slash: reaction || typing,
            emoji: if reaction { !detail.left_box } else { typing },
            focus_within: if reaction {
                !detail.left_box
            } else {
                self.focus_within_box(window, cx)
            },
        };
        let view = self.box_view(detail, placed, cx);
        let transcript = if reaction {
            detail.transcript_cache.sweep(false);
            reactions::transcript(self, live, detail, wide, cx)
        } else {
            self.parts.transcript()
        };
        detail::render_conversation(live, detail, self.message_box(cx), &view, transcript, cx).into_any_element()
    }
}
