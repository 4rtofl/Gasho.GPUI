// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the window does for the comments on a page: it sends them, as it sends what is written in the message box
//! ([`Root::deliver`]), to the session whose browser they were written in. They stay in the stack of [`Browser`] until
//! they are known to be taken, and it is told what became of each message ([`Browser::comments_answered`]).

use gasho_gpui::attachment::AttachmentQueue;
use gasho_gpui::browser::comments::{Comment, Stack, images, message};
use gasho_gpui::i18n;
use gasho_gpui::state::CommandResult;
use gpui::Context;

use super::super::{MAX_INPUT, NotSent, Picks, Root, Screen, failed, over_limit};
use super::Of;

impl Root {
    /// Sends the comments `ids` of the session `of` in one message: they stay until it is known to be taken.
    pub(super) fn post_comments(&mut self, of: &Of, ids: &[String], at_once: bool, cx: &mut Context<Self>) {
        // To the session whose browser this is, and to no other.
        if self.open_key().as_ref() != Some(of) {
            return;
        }
        let can_attach = self.can_attach_open();
        // All that is picked in the message box goes with them, as with a message, but the goal: what is written there is
        // one, and not they.
        let picks = Picks {
            goal: None,
            ..self.detail_ref().map(|detail| detail.picks.clone()).unwrap_or_default()
        };
        let browser = self.browser(cx);
        let (text, files) = {
            let stack = browser.read(cx).comments.stacks.get(of);
            let comments: Vec<&Comment> = (stack.into_iter().flat_map(Stack::kept))
                .filter(|comment| ids.contains(&comment.id))
                .collect();
            if comments.is_empty() {
                return;
            }
            let (files, names) = if can_attach {
                images(&comments)
            } else {
                (AttachmentQueue::default(), Vec::new())
            };
            (message(&comments, &names), files)
        };
        let sent = (self.comments_sendable(&text))
            .and_then(|()| self.sendable(&text, &files))
            .and_then(|()| self.deliver(text, files.clone(), picks, cx));
        match sent {
            Ok(mut sending) => {
                sending.attachments = files;
                browser.update(cx, |browser, _| {
                    if let Some(stack) = browser.comments.stacks.get_mut(of) {
                        stack.send(ids, &sending.request_id, at_once);
                    }
                });
                self.update_composer(cx, |composer| composer.sending_inputs.push(sending));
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

    /// The message of comments was refused, as `result` says.
    pub(in crate::ui) fn comments_refused(&mut self, result: &CommandResult, cx: &mut Context<Self>) {
        self.notice = Some(failed(&i18n::text("browser-comments-not-sent"), result));
        cx.notify();
    }
}
