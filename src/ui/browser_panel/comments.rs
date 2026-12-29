// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The comments on the page's elements: the one being written, in its bubble, and those kept in the stack of each
//! session until they are sent. They are sent as what is written in the message box is ([`Root::deliver`]).
//!
//! The stacks are in memory alone, and no other window's or device's. What is being written when the page goes (the
//! panel closes, another tab or session is opened, the connection is lost) goes into the stack, so as not to be lost;
//! Esc alone throws it away.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::browser::comments::{Comment, Stack, images, message};
use gasho_gpui::browser::{Element, MAX_MARKS, Mark, Rect, Request, same_page, shot};
use gpui::{Context, Entity, Focusable, ScrollHandle, Window, prelude::*};
use web_time::Instant;

use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::{MAX_INPUT, NotSent, Root, Screen, failed, over_limit};
use super::{Of, stack};
use gasho_gpui::attachment::AttachmentQueue;
use gasho_gpui::i18n;
use gasho_gpui::state::CommandResult;

/// The most a comment has, in UTF-16 units.
const MAX_COMMENT: usize = 4000;
/// How long a comment's page is waited for, once it is opened for it.
const COMES: Duration = Duration::from_secs(30);

pub(super) struct Comments {
    pub(super) field: Entity<TextInput>,
    pub(super) bubble: Option<Bubble>,
    stacks: HashMap<Of, Stack>,
    /// The stack is beside the page.
    pub(super) shown: bool,
    /// 「即時投稿」.
    pub(super) post_now: bool,
    /// The number of the last comment made, of all sessions.
    last: u64,
    /// The comment whose page was opened, and until when it is waited for.
    waited: Option<(String, Instant)>,
    /// The comment under the mouse in the stack: its element has an edge.
    pub(super) hovered: Option<String>,
    /// The field takes the keys as it is drawn next.
    focus_field: bool,
    /// What became of some of the stack was settled, and the panel is not drawn anew yet.
    settled: bool,
    pub(super) scroll: ScrollHandle,
}

/// The comment being written.
pub(super) struct Bubble {
    pub(super) id: String,
    pub(super) element: Element,
    image: Option<Arc<Vec<u8>>>,
    /// It is in the stack, with this text.
    pub(super) edits: Option<String>,
    /// Where its element was in the page last; none, as that is not known.
    pub(super) place: Option<Rect>,
}

impl Comments {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let field = cx.new(|cx| {
            TextInput::new(true, "", Placeholder::Text("browser-comment-hint"), cx)
                .comment()
                .max_len(MAX_COMMENT)
        });
        cx.subscribe(&field, |root, _, event, cx| match event {
            InputEvent::Submit => root.put_comment(cx),
            InputEvent::Edited => root.browser_changed(cx),
            _ => {}
        })
        .detach();
        Self {
            field,
            bubble: None,
            stacks: HashMap::new(),
            shown: false,
            post_now: false,
            last: 0,
            waited: None,
            hovered: None,
            focus_field: false,
            settled: false,
            scroll: ScrollHandle::new(),
        }
    }

    /// The panel shows the browser no more.
    pub(super) fn left(&mut self) {
        self.shown = false;
        self.hovered = None;
        self.goes_elsewhere();
    }

    /// The browser goes to a page the person asked for: not to a comment's.
    pub(super) fn goes_elsewhere(&mut self) {
        self.waited = None;
    }

    pub(super) fn takes_focus(&self) -> bool {
        self.focus_field && self.bubble.is_some()
    }
}

impl Root {
    /// The stack of the session whose browser is shown.
    fn stack(&self) -> Option<&Stack> {
        self.browser.comments.stacks.get(self.browser.of.as_ref()?)
    }

    fn stack_mut(&mut self) -> Option<&mut Stack> {
        let of = self.browser.of.clone()?;
        Some(self.browser.comments.stacks.entry(of).or_default())
    }

    /// The comments in the stack, in the order they were written.
    pub(super) fn comments_shown(&self) -> Vec<&Comment> {
        self.stack().map_or_else(Vec::new, |stack| stack.shown().collect())
    }

    /// How many of them are not sent.
    pub(super) fn comments_kept(&self) -> usize {
        self.stack().map_or(0, |stack| stack.kept().count())
    }

    /// A comment of the session `of` is on its way in `request`.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn comment_sent_for_test(&mut self, of: &Of, request: &str) {
        let element = serde_json::from_value(serde_json::json!({"label": "button", "selector": ["#a"],
            "url": "http://localhost:3000/", "rect": {"x": 0, "y": 0, "width": 8, "height": 8}}));
        let stack = self.browser.comments.stacks.entry(of.clone()).or_default();
        stack.put(Comment::new("c".into(), element.unwrap(), "直して".into()));
        stack.send(&["c".into()], request, false);
    }

    /// How many comments the stack of the session `of` has, and how many of them are to be sent.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn comments_left_for_test(&self, of: &Of) -> (usize, usize) {
        let stack = self.browser.comments.stacks.get(of);
        stack.map_or((0, 0), |stack| (stack.shown().count(), stack.kept().count()))
    }

    /// How many comments of the session `of` have an image.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn comment_images_for_test(&self, of: &Of) -> usize {
        let stack = self.browser.comments.stacks.get(of);
        stack.map_or(0, |stack| {
            stack.shown().filter(|comment| comment.image.is_some()).count()
        })
    }

    /// Whether a comment is in the bubble or in a session's stack, not sent. One on its way, or whose result was lost, is
    /// with the message it went in ([`Root::sending_inputs`], [`Root::unsent`]).
    #[cfg(not(target_family = "wasm"))]
    pub(in crate::ui) fn comments_written(&self, cx: &gpui::App) -> bool {
        let comments = &self.browser.comments;
        comments.stacks.values().any(|stack| stack.kept().next().is_some())
            || (comments.bubble.is_some() && !comments.field.read(cx).text().trim().is_empty())
    }

    pub(super) fn can_post_comments(&self) -> bool {
        self.comments_kept() > 0 && self.browser_unavailable().is_none()
    }

    /// Where the element of the mark `id` is in the page as it is drawn.
    pub(super) fn mark_place(&self, id: &str) -> Option<Rect> {
        let marks = &self.browser.open()?.frame.as_ref()?.marks;
        marks.iter().find(|mark| mark.id == id)?.rect
    }

    /// Asks for the places of the elements with a comment in the page shown, where they are not asked for already.
    pub(super) fn sync_marks(&mut self) {
        let Some(open) = self.browser.open() else { return };
        let Some(tab) = open.page() else { return };
        let mark = |id: &str, element: &Element| Mark {
            id: id.to_owned(),
            url: element.url.clone(),
            selector: element.selector.clone(),
        };
        let bubble = (self.browser.comments.bubble.as_ref()).map(|bubble| (bubble.id.as_str(), &bubble.element));
        let kept = self.stack().into_iter().flat_map(Stack::shown);
        let marks: Vec<Mark> = (bubble.into_iter())
            // The one written goes first, for its place to be told however many there are.
            .chain(
                kept.map(|comment| (comment.id.as_str(), &comment.element))
                    .filter(|(id, _)| bubble.is_none_or(|(written, _)| written != *id)),
            )
            .filter(|(_, element)| same_page(&element.url, &tab.url))
            .take(MAX_MARKS)
            .map(|(id, element)| mark(id, element))
            .collect();
        if open.marks.get(&tab.id).map_or(&[][..], Vec::as_slice) == marks {
            return;
        }
        let (view, tab) = (open.id.clone(), tab.id.clone());
        let sent = self.browser_send(Request::MarksSet {
            view,
            tab: tab.clone(),
            marks: marks.clone(),
        });
        if sent && let Some(open) = self.browser.open_mut() {
            open.marks.insert(tab, marks);
        }
    }

    /// The bubble goes where its element is in the frame that came; one no more in the page keeps its last place.
    pub(super) fn follow_comment_bubble(&mut self) {
        let Some(id) = self.browser.comments.bubble.as_ref().map(|bubble| bubble.id.clone()) else {
            return;
        };
        if let Some(place) = self.mark_place(&id)
            && let Some(bubble) = &mut self.browser.comments.bubble
        {
            bubble.place = Some(place);
        }
    }

    /// The element was pressed: a comment is written on it.
    pub(super) fn element_picked(&mut self, element: Element, cx: &mut Context<Self>) {
        self.browser.comments.last += 1;
        let id = format!("c{}", self.browser.comments.last);
        self.shoot_element(id.clone(), element.rect, cx);
        let bubble = Bubble {
            id,
            place: Some(element.rect),
            element,
            image: None,
            edits: None,
        };
        self.open_bubble(bubble, cx);
    }

    /// Cuts what is around `rect` out of the page as it is drawn, for the comment `id`.
    fn shoot_element(&self, id: String, rect: Rect, cx: &mut Context<Self>) {
        let Some(drawn) = self.browser.open().and_then(|open| open.frame.as_ref()) else {
            return;
        };
        let (page, css) = (drawn.image.clone(), drawn.css);
        let cut = cx.background_executor().spawn(async move {
            let size = page.size(0);
            let size = (size.width.0.max(0) as usize, size.height.0.max(0) as usize);
            shot::around(page.as_bytes(0)?, size, css, rect)
        });
        cx.spawn(async move |this, cx| {
            let Some(image) = cut.await.map(Arc::new) else { return };
            this.update(cx, |this, _| {
                let comments = &mut this.browser.comments;
                match comments.bubble.as_mut().filter(|bubble| bubble.id == id) {
                    Some(bubble) => bubble.image = Some(image),
                    // It was kept already, in whichever session.
                    None => (comments.stacks.values_mut()).for_each(|stack| stack.set_image(&id, image.clone())),
                }
            })
            .ok();
        })
        .detach();
    }

    fn open_bubble(&mut self, bubble: Bubble, cx: &mut Context<Self>) {
        let text = bubble.edits.clone().unwrap_or_default();
        self.browser.comments.bubble = Some(bubble);
        self.browser.comments.focus_field = true;
        self.browser
            .comments
            .field
            .update(cx, |field, cx| field.set_text_at(&text, text.len(), cx));
        self.browser.menu = None;
        self.browser.editing = false;
        self.rest_picking();
        self.release_page(cx);
        self.answer_select(false);
        self.sync_marks();
        self.browser_changed(cx);
    }

    /// The comment `id` of the stack is to be written again.
    fn edit_comment(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(comment) = (self.stack())
            .and_then(|stack| stack.get(id))
            .filter(|comment| comment.is_kept())
        else {
            return;
        };
        let bubble = Bubble {
            id: comment.id.clone(),
            element: comment.element.clone(),
            image: None,
            edits: Some(comment.text.clone()),
            place: self.mark_place(id),
        };
        self.open_bubble(bubble, cx);
    }

    /// The mark of the comment `id` was pressed.
    pub(super) fn press_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.keep_writing(cx) {
            self.edit_comment(id, cx);
        }
    }

    /// Whether what is written in the bubble is not kept yet: its field takes the keys again, and what was pressed
    /// beside it does nothing.
    pub(super) fn keep_writing(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(bubble) = &self.browser.comments.bubble else {
            return false;
        };
        let field = self.browser.comments.field.read(cx);
        let written = field.text().trim();
        if !field.is_composing() && (written.is_empty() || bubble.edits.as_deref() == Some(written)) {
            return false;
        }
        self.write_on(cx);
        true
    }

    /// The bubble's field takes the keys.
    fn write_on(&mut self, cx: &mut Context<Self>) {
        self.browser.comments.focus_field = true;
        self.browser_changed(cx);
    }

    /// The bubble goes, with what is written in it.
    pub(super) fn close_comment_bubble(&mut self, cx: &mut Context<Self>) {
        if self.browser.comments.bubble.take().is_none() {
            return;
        }
        self.browser.comments.focus_field = false;
        self.browser
            .comments
            .field
            .update(cx, |field, cx| field.set_text("", cx));
        self.browser.focus_page = true;
        self.sync_marks();
        self.browser_changed(cx);
    }

    /// Takes what is written in the bubble into the stack, `text`; its id there.
    fn keep_bubble(&mut self, text: &str, cx: &mut Context<Self>) -> Option<String> {
        let bubble = self.browser.comments.bubble.take()?;
        self.browser.comments.focus_field = false;
        self.browser
            .comments
            .field
            .update(cx, |field, cx| field.set_text("", cx));
        let id = bubble.id.clone();
        let stack = self.stack_mut()?;
        if !stack.edit(&id, text) {
            let mut comment = Comment::new(bubble.id, bubble.element, text.to_owned());
            comment.image = bubble.image;
            stack.put(comment);
        }
        Some(id)
    }

    /// The page the bubble is on goes, and not by Esc: what is written is kept.
    pub(super) fn settle_bubble(&mut self, cx: &mut Context<Self>) {
        if self.browser.comments.bubble.is_none() {
            return;
        }
        let text = self.browser.comments.field.read(cx).text().trim().to_owned();
        if text.is_empty() {
            self.browser.comments.bubble = None;
            self.browser.comments.focus_field = false;
            self.browser
                .comments
                .field
                .update(cx, |field, cx| field.set_text("", cx));
        } else {
            self.keep_bubble(&text, cx);
        }
    }

    /// 「追加」, 「保存」 or 「投稿」: what is written goes into the stack or, with 「即時投稿」, to the agent at once.
    pub(super) fn put_comment(&mut self, cx: &mut Context<Self>) {
        let field = self.browser.comments.field.read(cx);
        let text = field.text().trim().to_owned();
        if field.is_composing() || text.is_empty() || self.browser_unavailable().is_some() {
            self.write_on(cx);
            return;
        }
        let Some(id) = self.keep_bubble(&text, cx) else { return };
        self.browser.focus_page = true;
        if self.browser.comments.post_now {
            self.end_picking(cx);
            self.post_comments(vec![id], true, cx);
        }
        self.sync_marks();
        self.browser_changed(cx);
    }

    /// 「コメントをすべて投稿する」.
    pub(super) fn post_all_comments(&mut self, cx: &mut Context<Self>) {
        self.browser.menu = None;
        self.settle_bubble(cx);
        if self.picking() {
            self.end_picking(cx);
        }
        let ids = self.stack().map_or_else(Vec::new, |stack| {
            stack.kept().map(|comment| comment.id.clone()).collect()
        });
        self.post_comments(ids, false, cx);
        self.sync_marks();
        self.browser_changed(cx);
    }

    /// Sends the comments `ids` in one message, as the message box sends: they stay until it is known to be taken.
    fn post_comments(&mut self, ids: Vec<String>, at_once: bool, cx: &mut Context<Self>) {
        // To the session whose browser this is, and to no other.
        let of = self.browser.of.clone();
        if ids.is_empty() || of.is_none() || of != self.open_key() {
            return;
        }
        let can_attach = self.can_attach_open();
        let Some(stack) = self.stack() else { return };
        let comments: Vec<&Comment> = stack.kept().filter(|comment| ids.contains(&comment.id)).collect();
        if comments.is_empty() {
            return;
        }
        let (files, names) = if can_attach {
            images(&comments)
        } else {
            (AttachmentQueue::default(), Vec::new())
        };
        let text = message(&comments, &names);
        let sent = (self.comments_sendable(&text))
            .and_then(|()| self.sendable(&text, &files))
            .and_then(|()| self.deliver(text, files.clone(), cx));
        match sent {
            Ok(mut sending) => {
                sending.attachments = files;
                if let Some(stack) = self.stack_mut() {
                    stack.send(&ids, &sending.request_id, at_once);
                }
                self.sending_inputs.push(sending);
            }
            Err(why) => {
                let why = match why {
                    NotSent::Said(why) | NotSent::Files(why) => why,
                    NotSent::Nothing => i18n::text("browser-session-takes-none").into(),
                };
                self.notice =
                    Some(i18n::text_with("browser-comments-not-sent-why", [("why", why.as_str().into())]).into());
            }
        }
        cx.notify();
    }

    /// What keeps `text`, of comments, from being sent, that the message box is not there to say.
    pub(super) fn comments_sendable(&self, text: &str) -> Result<(), NotSent> {
        // What Claude asks, over the message box, is to be answered first: the comments stay in the stack until then.
        if let Screen::Connected(live) = &self.screen
            && live.keyed_card().is_some()
        {
            return Err(NotSent::Said(i18n::text("browser-comments-answer-first").into()));
        }
        if over_limit(text) {
            let why = i18n::text_with("browser-comments-too-long", [("max", i18n::plain(MAX_INPUT))]);
            return Err(NotSent::Said(why.into()));
        }
        Ok(())
    }

    /// Whether the message `request`, sent to the session `of`, was taken (`sent`); whether it was of comments. Those
    /// not sent are kept in the stack, and are not put in the message box.
    pub(in crate::ui) fn comments_answered(&mut self, of: &Of, request: &str, sent: bool) -> bool {
        (self.browser.comments.stacks.get_mut(of)).is_some_and(|stack| stack.answered(request, sent))
    }

    /// The message `request` of comments was refused, as `result` says.
    pub(in crate::ui) fn comments_refused(&mut self, result: &CommandResult, cx: &mut Context<Self>) {
        self.notice = Some(failed(&i18n::text("browser-comments-not-sent"), result));
        self.comments_changed(cx);
        cx.notify();
    }

    pub(in crate::ui) fn comments_lost(&mut self, of: &Of, request: &str) {
        if let Some(stack) = self.browser.comments.stacks.get_mut(of) {
            stack.lost(request);
        }
    }

    /// The message `request`, whose result was lost, was `sent`, as the conversation shows it, or is looked for no more:
    /// its comments are then in the stack to be sent again.
    pub(in crate::ui) fn comments_settled(&mut self, of: &Of, request: &str, sent: bool) {
        self.browser.comments.settled |= self.comments_answered(of, request, sent);
    }

    pub(in crate::ui) fn show_settled_comments(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.browser.comments.settled) {
            self.comments_changed(cx);
        }
    }

    /// Comments came into the stack or went from it, not by what was done in the panel.
    pub(in crate::ui) fn comments_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_marks();
        self.browser_changed(cx);
    }

    /// The session `from` goes on as `to` (/clear).
    pub(in crate::ui) fn move_comments(&mut self, from: &Of, to: &Of, cx: &mut Context<Self>) {
        if self.browser.of.as_ref() == Some(from) {
            self.settle_bubble(cx);
        }
        let stacks = &mut self.browser.comments.stacks;
        if let Some(stack) = stacks.remove(from) {
            stacks.entry(to.clone()).or_default().append(stack);
        }
    }

    pub(in crate::ui) fn forget_comments(&mut self, of: &Of) {
        self.browser.comments.stacks.remove(of);
    }

    /// The comments of every session go, and the one being written with them.
    pub(in crate::ui) fn forget_all_comments(&mut self, cx: &mut Context<Self>) {
        let comments = &mut self.browser.comments;
        comments.stacks.clear();
        comments.bubble = None;
        comments.focus_field = false;
        comments.waited = None;
        comments.hovered = None;
        comments.field.update(cx, |field, cx| field.set_text("", cx));
        self.comments_changed(cx);
    }

    pub(super) fn toggle_post_now(&mut self, cx: &mut Context<Self>) {
        let on = !self.browser.comments.post_now;
        self.browser.comments.post_now = on;
        if let Err(e) = self.save_config(|saved| saved.panel_flags.browser_post_now = on) {
            self.notice = Some(i18n::text_with("browser-comment-post-now-not-kept", [("error", e.into())]).into());
            cx.notify();
        }
        self.write_on(cx);
    }

    pub(super) fn delete_comment(&mut self, id: &str, cx: &mut Context<Self>) {
        if self
            .browser
            .comments
            .bubble
            .as_ref()
            .is_some_and(|bubble| bubble.id == id)
        {
            self.close_comment_bubble(cx);
        }
        if let Some(stack) = self.stack_mut() {
            stack.remove(id);
        }
        self.browser.comments.hovered.take_if(|hovered| hovered == id);
        self.comments_changed(cx);
    }

    pub(super) fn toggle_stack(&mut self, cx: &mut Context<Self>) {
        self.browser.menu = None;
        self.browser.comments.shown = !self.browser.comments.shown;
        self.browser.comments.hovered = None;
        // The panel is wider with it.
        cx.notify();
        self.browser_changed(cx);
    }

    /// The comment `id` was picked in the stack: its page is shown, scrolled to its element, and it is written again.
    pub(super) fn open_comment(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.keep_writing(cx) {
            return;
        }
        let Some(url) = (self.stack())
            .and_then(|stack| stack.get(id))
            .map(|comment| comment.element.url.clone())
        else {
            return;
        };
        self.close_comment_bubble(cx);
        if stack::lies_over(self) {
            self.toggle_stack(cx);
        }
        let Some(open) = self.browser.open() else { return };
        let on_it = |tab: &&gasho_gpui::browser::Tab| tab.error.is_none() && same_page(&tab.url, &url);
        if open.page().filter(on_it).is_none() {
            let tabs = open.state.as_ref().map_or(&[][..], |state| &state.tabs);
            match tabs.iter().find(on_it).map(|tab| tab.id.clone()) {
                Some(tab) => self.select_browser_tab(tab, cx),
                None => self.browser_go(url, cx),
            }
        }
        self.browser.comments.waited = Some((id.to_owned(), Instant::now() + COMES));
        self.comment_s_page_came(cx);
    }

    /// Shows the comment waited for, once its page is there.
    pub(super) fn comment_s_page_came(&mut self, cx: &mut Context<Self>) {
        let Some((id, until)) = self.browser.comments.waited.clone() else {
            return;
        };
        let comment = self.stack().and_then(|stack| stack.get(&id));
        let Some(comment) = comment.filter(|_| Instant::now() < until) else {
            self.browser.comments.waited = None;
            return;
        };
        let Some(open) = self.browser.open() else { return };
        let Some(tab) = open
            .page()
            .filter(|tab| !tab.loading && same_page(&tab.url, &comment.element.url))
        else {
            return;
        };
        let reveal = Request::ElementReveal {
            view: open.id.clone(),
            tab: tab.id.clone(),
            selector: comment.element.selector.clone(),
        };
        self.browser_send(reveal);
        self.browser.comments.waited = None;
        self.edit_comment(&id, cx);
    }

    /// As the panel is drawn: the bubble's field takes the keys it was to take, once it is there to.
    pub(super) fn sync_comment_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ctrl_enter_send = self.ctrl_enter_send && gasho_gpui::trial::CTRL_ENTER_SEND;
        let field = &self.browser.comments.field;
        if field.read(cx).is_ctrl_enter_send() != ctrl_enter_send {
            field.update(cx, |field, _| field.set_ctrl_enter_send(ctrl_enter_send));
        }
        if self.browser.comments.takes_focus() && self.browser_space().is_some() {
            self.browser.comments.focus_field = false;
            window.focus(&self.browser.comments.field.focus_handle(cx), cx);
        }
    }
}
