// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What was sent from the message box of a view as the connection to gasho-hub was lost: it may have been sent or not.
//! It is kept by its session with what that one's own box sent so ([`ComposerView::unsent`], gasho-web's `useUnsent`),
//! whatever the view shows since: it is put back in the box of the view when asked, and goes once a conversation read
//! shows it or what was sent after it, and as the person writes on or closes the bubble that tells of
//! it. Each view is told how many there are of its session ([`Talk::unsent`]).
//!
//! [`ComposerView::unsent`]: super::super::composer::view::ComposerView

use std::collections::HashMap;

use gasho_gpui::attachment::AttachmentQueue;
use gasho_gpui::plugin_tree::SessionRef;
use gpui::{App, Context, Entity};

use super::super::composer::bubble::Source;
use super::super::detail::UnsentView;
use super::super::plugin_tree_view::Talk;
use super::super::{Root, Screen, Unsent, settle_unsent_list, trial};
use super::PluginView;
use super::embeds::{Errand, Message};

fn key(of: &SessionRef) -> (String, String) {
    (of.machine.clone(), of.session_id.clone())
}

impl Root {
    /// The messages `lost` on their way from the views to their sessions, each with its request, are kept with those of
    /// the sessions' own boxes. One whose session is gone meanwhile has no box to go back to.
    pub(super) fn keep_unsent(&mut self, lost: Vec<(SessionRef, String, Message)>, cx: &mut Context<Self>) {
        for (session, request_id, message) in lost {
            let there = (self.live_mut())
                .is_some_and(|live| (live.machines.session(&session.machine, &session.session_id)).is_some());
            if !there {
                continue;
            }
            let key = key(&session);
            let waited = (self.pending_inputs.get(&key).into_iter().flatten())
                .map(|pending| pending.request_id.clone())
                .collect();
            let unsent = Unsent {
                request_id,
                waited,
                text: message.text,
                goal: None,
                attachments: AttachmentQueue::default(),
                thumbs: HashMap::new(),
                after: message.after,
                at: message.at,
            };
            self.update_composer(cx, |composer| {
                let list = composer.unsent.entry(key).or_default();
                list.push(unsent);
                // The oldest is put back first, whichever box it was sent from.
                list.sort_by(|a, b| a.at.total_cmp(&b.at));
            });
        }
        self.tell_unsent(cx);
        cx.notify();
    }

    /// The conversations the views show may have some of them by now: those were sent. As they have one sent after them,
    /// the person has gone on without them.
    pub(super) fn settle_unsent(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let views: Vec<_> = live.plugin_views.all().cloned().collect();
        let mut gone = false;
        // Those told of no more, and whether they are known to have been sent.
        let mut settled = Vec::new();
        for view in views {
            let kept = view.read(cx).kept.clone();
            let mut talk = kept.talk.borrow_mut();
            let Some(talk) = talk.as_mut().filter(|talk| talk.reads) else {
                continue;
            };
            let delivered = talk.delivered();
            if delivered.is_some() {
                talk.goes_on();
            }
            let key = key(&talk.session);
            gone |= self.update_composer(cx, |composer| {
                let Some(list) = composer.unsent.get_mut(&key) else {
                    return false;
                };
                let before = list.len();
                let recorded = settle_unsent_list(list, talk.transcript());
                settled.extend(recorded.into_iter().map(|request| (key.clone(), request, true)));
                list.retain(|unsent| {
                    let kept = delivered.is_none_or(|at| unsent.at >= at);
                    if !kept {
                        settled.push((key.clone(), unsent.request_id.clone(), false));
                    }
                    kept
                });
                let gone = list.len() < before;
                if list.is_empty() {
                    composer.unsent.remove(&key);
                }
                gone
            });
        }
        for (key, request, sent) in settled {
            trial::input_answered(self, &key, &request, sent, cx);
        }
        if gone {
            self.tell_unsent(cx);
            cx.notify();
        }
    }

    /// What there is to say of them over the conversation `talk`.
    fn unsent_of(&self, talk: &Talk, cx: &App) -> Option<UnsentView> {
        let list = self.composer.read(cx).unsent.get(&key(&talk.session))?;
        let first = list.first()?;
        Some(UnsentView {
            count: list.len(),
            // The box of a view takes no files.
            can_put_back: !first.text.is_empty(),
        })
    }

    /// The views that say something else of them than there is to say now, each with that.
    fn untold(&self, cx: &App) -> Vec<(Entity<PluginView>, Option<UnsentView>)> {
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        (live.plugin_views.all())
            .filter_map(|view| {
                let talk = view.read(cx).kept.talk.borrow();
                let talk = talk.as_ref()?;
                let now = self.unsent_of(talk, cx);
                (talk.unsent != now).then(|| (view.clone(), now))
            })
            .collect()
    }

    /// Each view says what there is to say of them now.
    pub(super) fn tell_unsent(&mut self, cx: &mut Context<Self>) {
        for (view, now) in self.untold(cx) {
            view.update(cx, |view, cx| {
                if let Some(talk) = view.kept.talk.borrow_mut().as_mut() {
                    talk.unsent = now;
                }
                cx.notify();
            });
        }
    }

    /// [`Root`] is being drawn again: the views follow what became of them on the session's own screen.
    pub(in crate::ui) fn follow_unsent(&self, cx: &mut Context<Self>) {
        if self.untold(cx).is_empty() {
            return;
        }
        let root = cx.weak_entity();
        cx.defer(move |cx| {
            root.update(cx, |root, cx| root.tell_unsent(cx)).ok();
        });
    }

    /// Puts the text of the oldest of them of the session `of` back in the message box of `view`, after what is written
    /// there. Its files stay, to be put back in the session's own box.
    pub(super) fn put_back_in_view(&mut self, view: &Entity<PluginView>, of: &SessionRef, cx: &mut Context<Self>) {
        if !view.read(cx).has_box_of(of) {
            return;
        }
        let key = key(of);
        let taken = self.update_composer(cx, |composer| {
            let list = composer.unsent.get_mut(&key)?;
            let first = list.first_mut().filter(|first| !first.text.is_empty())?;
            let taken = (std::mem::take(&mut first.text), first.request_id.clone());
            if first.attachments.is_empty() {
                list.remove(0);
            }
            if list.is_empty() {
                composer.unsent.remove(&key);
            }
            Some(taken)
        });
        let Some((text, request_id)) = taken else { return };
        // It is in the box of the view, and nowhere else.
        trial::input_answered(self, &key, &request_id, true, cx);
        view.update(cx, |view, cx| view.takes_back(&text, cx));
        self.tell_unsent(cx);
        cx.notify();
    }

    /// Forgets those of the session `of`, as [`Root::dismiss_unsent`] does on its own screen.
    pub(super) fn forget_unsent(&mut self, of: &SessionRef, cx: &mut Context<Self>) {
        let key = key(of);
        let list = self.update_composer(cx, |composer| composer.unsent.remove(&key));
        for unsent in list.unwrap_or_default() {
            trial::input_answered(self, &key, &unsent.request_id, false, cx);
        }
        self.tell_unsent(cx);
        cx.notify();
    }
}

impl PluginView {
    /// Whether it has the message box of the session `of`.
    fn has_box_of(&self, of: &SessionRef) -> bool {
        (self.kept.talk.borrow().as_ref()).is_some_and(|talk| talk.session == *of && talk.input.is_some())
    }

    /// The bubble over its message box, which tells of `source`, is closed.
    pub(super) fn close_said(&mut self, source: Source, cx: &mut Context<Self>) {
        if source == Source::Unsent {
            self.of_unsent(Errand::ForgetUnsent, cx);
        } else if let Some(talk) = self.kept.talk.borrow_mut().as_mut() {
            talk.say_no_more();
        }
        cx.notify();
    }

    /// The person wrote in its message box: all its bubble had to say goes, as that of the session's own box does
    /// ([`Root::box_rewritten`]).
    pub(super) fn box_rewritten(&mut self, cx: &mut Context<Self>) {
        let told = (self.kept.talk.borrow_mut().as_mut()).is_some_and(|talk| {
            talk.say_no_more();
            talk.unsent.is_some()
        });
        if told {
            self.of_unsent(Errand::ForgetUnsent, cx);
        }
        cx.notify();
    }

    /// `text` is in its message box after what is written there, which has the keys.
    fn takes_back(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some((node, input)) = self.tree.as_ref().and_then(|tree| self.message_box(tree)) else {
            return;
        };
        let typed = input.read(cx).text().trim_end().to_owned();
        let value = if typed.is_empty() {
            text.to_owned()
        } else {
            format!("{typed}\n{text}")
        };
        input.update(cx, |input, cx| input.set_text_at(&value, value.len(), cx));
        self.autofocus = Some(node);
        cx.notify();
    }
}
