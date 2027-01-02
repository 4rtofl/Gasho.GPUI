// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Sending prompts, attachments, file saving, and permission answers on `Root`.

use super::*;

impl Live {
    /// What a message to the session `session_id` of `machine` tells its agent of 合掌モード, which is `on` or not
    /// ([`gasho_gpui::trial::gassho_mode`]).
    pub(super) fn gassho_mode_for(&self, machine: &str, session_id: &str, on: bool) -> Option<bool> {
        let (machine, session) = self.machines.session(machine, session_id)?;
        gasho_gpui::trial::gassho_mode(Some(machine), session.agent(), on)
    }
}

impl Root {
    pub(super) fn send_input(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[INPUT], cx) {
            return;
        }
        let raw_text = self.message_box(cx).read(cx).text().to_owned();
        let Some((attachments, picks)) =
            (self.detail_ref()).map(|detail| (detail.attachments.clone(), detail.picks.clone()))
        else {
            return;
        };
        match self.sendable(&raw_text, &attachments) {
            Ok(()) => {}
            Err(NotSent::Nothing) => return,
            Err(NotSent::Files(why)) => {
                self.say_attach_error(why, cx);
                return;
            }
            Err(NotSent::Said(why)) => {
                if let Some(detail) = self.detail_mut() {
                    detail.notice = None;
                    detail.error = Some(why);
                    cx.notify();
                }
                return;
            }
        }
        #[cfg(feature = "canary")]
        if self.detail_ref().is_some_and(trial::sends_later) {
            self.schedule_input(raw_text.trim(), cx);
            return;
        }
        let sent = self.deliver(raw_text, attachments, picks, cx);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.notice = None;
        let mut sending = match sent {
            Ok(sending) => sending,
            Err(why) => {
                if let NotSent::Said(why) = why {
                    detail.error = Some(why);
                }
                cx.notify();
                return;
            }
        };
        detail.error = None;
        detail.sent_unknown = false;
        detail.attach_error = None;
        detail.picks.goal = None;
        // Emptied at once, and in the history at once (gasho-web's `submit`): another can be written and sent while this
        // one's result is awaited, and what it held comes back should it not be taken.
        sending.attachments = std::mem::take(&mut detail.attachments);
        sending.thumbs = std::mem::take(&mut detail.attachment_thumbs);
        if !sending.text.is_empty() {
            self.update_composer(cx, |composer| composer.remember(sending.key.clone(), &sending.text));
        }
        self.message_box(cx).update(cx, |input, cx| input.set_text("", cx));
        self.update_composer(cx, |composer| composer.sending_inputs.push(sending));
        cx.notify();
    }

    /// Whether `raw_text` with `attachments` can be sent now to the session open.
    pub(super) fn sendable(&self, raw_text: &str, attachments: &AttachmentQueue) -> Result<(), NotSent> {
        let Screen::Connected(live) = &self.screen else {
            return Err(NotSent::Nothing);
        };
        let (Some((machine, session)), Some(_)) = (live.open_session(), &live.detail) else {
            return Err(NotSent::Nothing);
        };
        if !session.managed || !machine.connected {
            return Err(NotSent::Nothing);
        }
        if !attachments.is_empty() && !attachment::allows_attachments(machine, session) {
            return Err(NotSent::Said(i18n::text("app-attach-remove").into()));
        }
        attachment::validate_send(raw_text, attachments, over_limit(raw_text)).map_err(|why| {
            if why.is_empty() {
                NotSent::Nothing
            } else if why == attachment::shell_takes_no_files() {
                NotSent::Files(why.into())
            } else {
                NotSent::Said(why.into())
            }
        })
    }

    /// Sends `raw_text` with `attachments` to the session open, which is to be [`Self::sendable`], switching it to
    /// `picks`: what it is shown as in the conversation, and what is to be kept until its result comes
    /// ([`ComposerView::sending_inputs`]), without the files, which whoever sends them gives.
    pub(super) fn deliver(
        &mut self,
        raw_text: String,
        attachments: AttachmentQueue,
        picks: Picks,
        cx: &mut Context<Self>,
    ) -> Result<Sending, NotSent> {
        let text = raw_text.trim().to_owned();
        let request_id = self.request_id();
        let gassho = trial::gassho_mode(self);
        let Screen::Connected(live) = &mut self.screen else {
            return Err(NotSent::Nothing);
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return Err(NotSent::Nothing);
        };
        let key = (
            detail.transcript().machine.clone(),
            detail.transcript().session_id.clone(),
        );
        // Only what differs from what the session uses now is switched.
        let pickers::Switches { model, effort, own } = pickers::switches(machine, session, &picks);
        let catalog = pickers::catalog_of(machine, session);
        let next = pickers::next_claude_model(machine, session, &picks, catalog);
        let ultracode = picks
            .ultracode
            .filter(|u| model::supports(&machine.features, "ultracode") && *u != session.ultracode);
        // Fast only where its switch is drawn: with the button of the tools, and not on Sonnet or Haiku.
        let fast = picks.fast.filter(|f| {
            *f != session.fast
                && gasho_gpui::trial::PROMPT_TOOLS
                && pickers::fast_offered(machine, session, &next, catalog)
        });
        let file_names = attachments.names();
        let attachments = (!attachments.is_empty()).then_some(attachments);
        let tools = trial::agent_tools(machine, session, &picks);
        let switched = |tool: Option<pickers::Switch>| tool.and_then(pickers::Switch::switched);
        let fast = fast.or(switched(tools.fast));
        let (plan, goal, orchestration, simplify) = (
            switched(tools.plan),
            switched(tools.goal),
            switched(tools.orchestration),
            switched(tools.simplify),
        );
        let gassho_mode = gasho_gpui::trial::gassho_mode(Some(machine), session.agent(), gassho);
        let after = detail.transcript().start + detail.transcript().entries.len() as u64;
        // Sent while Claude is stopped, it shows at once as the newest page (gasho-web's `newPage`).
        let page = live.sends_new_page() && turns::begins_turn(&text);
        let (machine_id, session_id, input) = (key.0.clone(), key.1.clone(), text.clone());
        let input_request = request_id.clone();
        // Just Chat's box sends as a plugin's does in gasho-web (`sendFromPlugin`), which the operations log names.
        let via = (live.route == Route::JustChat).then(|| gasho_gpui::just_chat::JustChat::ID.to_owned());
        // Up to 10 MB of files, encoded where the screen does not wait for them.
        let sent = live.send_with(move || ClientToHub::SessionInput {
            request_id: input_request,
            machine: machine_id,
            session_id,
            text: input,
            model,
            effort,
            ultracode,
            fast,
            plan,
            goal,
            orchestration,
            simplify,
            gassho_mode,
            agent_model: own.model,
            agent_effort: own.effort,
            files: attachments.map(|a| a.to_input_files()),
            via,
        });
        if let Err(e) = sent {
            return Err(NotSent::Said(e.to_string().into()));
        }
        if let Some(detail) = &mut live.detail {
            detail.scroll_to_bottom();
        }
        self.pending_inputs.entry(key.clone()).or_default().push(Pending {
            text: text.clone(),
            files: file_names,
            state: PendingState::Sending,
            request_id: request_id.clone(),
            after,
            while_working: false,
            sent_at: None,
            page,
            at: now_ms(),
        });
        cx.notify();
        Ok(Sending {
            key,
            request_id,
            text,
            typed: raw_text,
            attachments: AttachmentQueue::default(),
            thumbs: HashMap::new(),
            picks,
            after,
            at: now_ms(),
        })
    }

    /// The inputs whose results the connection took with it: kept to be put back when asked ([`Unsent`]), but for a
    /// chat's, which its box says may not have been sent (gasho-web's `MessageInput`) while the chat is open.
    pub(super) fn clear_inflight_inputs(&mut self, cx: &mut App) {
        let inflight = self.update_composer(cx, |composer| std::mem::take(&mut composer.sending_inputs));
        for sending in inflight {
            trial::input_lost(self, &sending.key, &sending.request_id, cx);
            if let Some(list) = self.pending_inputs.get_mut(&sending.key) {
                list.retain(|p| p.request_id != sending.request_id);
                if list.is_empty() {
                    self.pending_inputs.remove(&sending.key);
                }
            }
            // The bubble of the input tells of the loss: it is not said again once that goes.
            if let Some(detail) = self.detail_mut()
                && detail.transcript().is_for(&sending.key.0, &sending.key.1)
            {
                detail.error.take_if(|error| error.as_str() == result_lost());
            }
            if let Screen::Connected(live) = &mut self.screen
                && let Some((_, session)) = live.machines.session(&sending.key.0, &sending.key.1)
                && session.profile == Some(SessionProfile::Chat)
            {
                if let Some(detail) = &mut live.detail
                    && detail.transcript().is_for(&sending.key.0, &sending.key.1)
                {
                    detail.notice = None;
                    detail.sent_unknown = true;
                }
                continue;
            }
            let waited = (self.pending_inputs.get(&sending.key).into_iter().flatten())
                .map(|p| p.request_id.clone())
                .collect();
            let unsent = Unsent {
                request_id: sending.request_id,
                waited,
                text: sending.text,
                goal: sending.picks.goal,
                attachments: sending.attachments,
                thumbs: sending.thumbs,
                after: sending.after,
                at: sending.at,
            };
            self.update_composer(cx, |composer| {
                composer.unsent.entry(sending.key).or_default().push(unsent)
            });
        }
    }

    /// What is said over the box of `detail`'s inputs whose results were lost.
    pub(super) fn unsent_view(&self, detail: &Detail, cx: &App) -> Option<detail::UnsentView> {
        let transcript = detail.transcript();
        let list = (self.composer.read(cx).unsent).get(&(transcript.machine.clone(), transcript.session_id.clone()))?;
        let first = list.first()?;
        Some(detail::UnsentView {
            count: list.len(),
            can_put_back: !first.text.is_empty() || self.can_attach_open() && !first.attachments.is_empty(),
        })
    }

    /// Puts the oldest input that may not have been sent back in the message box, after what was typed since: each goes
    /// back as it was sent, to be sent again on its own. Files the box does not take now stay to put back.
    pub(super) fn put_back_unsent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.open_key() else {
            return;
        };
        let can_attach = self.can_attach_open();
        // Out of the list as it is put back, and in it again with the files the box did not take.
        let first = self.update_composer(cx, |composer| {
            let list = composer.unsent.get_mut(&key).filter(|list| !list.is_empty())?;
            Some(list.remove(0))
        });
        let Some(mut first) = first else {
            return;
        };
        let text = std::mem::take(&mut first.text);
        let request_id = first.request_id.clone();
        let goal = first.goal;
        let mut over = None;
        if let Screen::Connected(live) = &mut self.screen
            && let Some(detail) = &mut live.detail
            && can_attach
        {
            for (was, now) in detail.attachments.take_fitting(&mut first.attachments) {
                if let Some(thumb) = first.thumbs.remove(&was) {
                    detail.attachment_thumbs.insert(now, thumb);
                }
            }
            if !first.attachments.is_empty() {
                over = Some(if detail.attachments.len() < attachment::MAX_FILES {
                    i18n::text_with(
                        "composer-attach-too-large-together",
                        [("size", i18n::plain(attachment::MAX_TOTAL_BYTES / (1024 * 1024)))],
                    )
                } else {
                    i18n::text_with("composer-attach-too-many", [("count", attachment::MAX_FILES.into())])
                });
            }
        }
        self.update_composer(cx, |composer| {
            if !first.attachments.is_empty() {
                composer.unsent.entry(key.clone()).or_default().insert(0, first);
            } else if composer.unsent.get(&key).is_some_and(Vec::is_empty) {
                composer.unsent.remove(&key);
            }
        });
        if !text.is_empty() {
            let empty = {
                let input = self.message_box(cx).read(cx);
                input.text().is_empty() && !input.is_composing()
            };
            let typed = self.message_box(cx).read(cx).text().trim_end().to_owned();
            let value = if typed.is_empty() {
                text
            } else {
                format!("{typed}\n{text}")
            };
            self.history_edited(cx);
            self.message_box(cx)
                .update(cx, |input, cx| input.set_text_at(&value, value.len(), cx));
            if empty && let Some(detail) = self.detail_mut() {
                // What was typed since is not the goal (matches `handle_input_result`).
                detail.picks.goal = goal.or(detail.picks.goal);
            }
        }
        if let Some(over) = over {
            self.say_attach_error(over.into(), cx);
        }
        // It is in the box, and nowhere else.
        trial::input_answered(self, &key, &request_id, true, cx);
        window.focus(&self.focus(INPUT, cx), cx);
        cx.notify();
    }

    /// Forgets the inputs that may not have been sent, which the bubble over the box told of.
    pub(super) fn dismiss_unsent(&mut self, cx: &mut Context<Self>) {
        let forgot = self.open_key().and_then(|key| {
            let list = self.update_composer(cx, |composer| composer.unsent.remove(&key))?;
            Some((key, list))
        });
        // The views of the plugins tell of them too.
        if let Some((key, list)) = forgot {
            for unsent in list {
                trial::input_answered(self, &key, &unsent.request_id, false, cx);
            }
            cx.notify();
        } else {
            self.composer_shows(cx);
        }
    }

    /// Closes the bubble over the message box, which says what `source` tells.
    pub(super) fn close_said(&mut self, source: composer::bubble::Source, cx: &mut Context<Self>) {
        use composer::bubble::Source;
        if source == Source::Unsent {
            self.dismiss_unsent(cx);
        }
        if let Some(detail) = self.detail_mut() {
            match source {
                Source::Failed => {
                    detail.error = None;
                    detail.attach_error = None;
                }
                Source::Unsent => detail.sent_unknown = false,
                Source::Notice => detail.notice = None,
                Source::State(state) => detail.closed_state = Some(state),
            }
        }
        cx.notify();
    }

    /// The person wrote in the message box: all its bubble had to say goes.
    pub(super) fn box_rewritten(&mut self, cx: &mut Context<Self>) {
        self.dismiss_unsent(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let state = (live.open_session()).and_then(|(machine, session)| {
            composer::bubble::State::of(machine, session, live.composer_pages().is_some())
        });
        if let Some(detail) = &mut live.detail {
            detail.error = None;
            detail.attach_error = None;
            detail.sent_unknown = false;
            detail.notice = None;
            detail.closed_state = state.or(detail.closed_state);
        }
    }

    /// The working servers told of their sessions: what the bubble over the message box said of the open one's state
    /// goes as that changes, and a state closed is told again once it comes back.
    pub(super) fn follow_said(&mut self) {
        use composer::bubble::State;
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine, session)) = live.open_session() else {
            return;
        };
        let seen = (machine.connected, session.status);
        let states = [false, true].map(|paged| State::of(machine, session, paged));
        if let Some(detail) = &mut live.detail {
            let unswitched = detail.unswitched.as_ref().map(|(_, why)| why);
            if detail.seen_state.replace(seen).is_some_and(|before| before != seen)
                && detail.notice.as_ref() != unswitched
            {
                detail.notice = None;
            }
            detail.closed_state.take_if(|closed| !states.contains(&Some(*closed)));
        }
    }

    /// The open session's `(machine, session_id)`.
    pub(super) fn open_key(&self) -> Option<(String, String)> {
        self.detail_ref()
            .map(|d| (d.transcript().machine.clone(), d.transcript().session_id.clone()))
    }

    /// Drops what was picked in the sessions' message boxes that they now run with ([`Picks::settle`]).
    pub(super) fn settle_picks(&mut self, cx: &mut App) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Some(detail) = &mut live.detail
            && let Some((machine, session)) = live
                .machines
                .session(&detail.transcript().machine, &detail.transcript().session_id)
        {
            detail
                .picks
                .settle(machine, session, pickers::catalog_of(machine, session));
        }
        self.composer.update(cx, |composer, _| {
            composer.kept_picks.retain(|(machine, session_id), picks| {
                if let Some((machine, session)) = live.machines.session(machine, session_id) {
                    picks.settle(machine, session, pickers::catalog_of(machine, session));
                }
                *picks != Picks::default()
            })
        });
    }

    pub(super) fn settle_open_pending(&mut self, cx: &mut App) {
        if self.pending_inputs.is_empty() && self.composer.read(cx).unsent.is_empty() {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        let transcript = detail.transcript();
        let key = (transcript.machine.clone(), transcript.session_id.clone());
        let mut delivered = Vec::new();
        if let Some(list) = self.pending_inputs.get_mut(&key) {
            delivered = settle_pending_list(list, transcript);
            if list.is_empty() {
                self.pending_inputs.remove(&key);
            }
        }
        // Those told of no more, and whether they are known to have been sent.
        let mut settled: Vec<(String, bool)> = Vec::new();
        self.composer.update(cx, |composer, _| {
            if let Some(list) = composer.unsent.get_mut(&key) {
                let recorded = settle_unsent_list(list, transcript);
                settled.extend(recorded.into_iter().map(|request| (request, true)));
                // The bubble goes as an instruction sent after them is delivered.
                list.retain(|u| {
                    let kept = delivered.iter().all(|id| u.waited.contains(id));
                    if !kept {
                        settled.push((u.request_id.clone(), false));
                    }
                    kept
                });
                if list.is_empty() {
                    composer.unsent.remove(&key);
                }
            }
        });
        let unswitched = detail.unswitched.as_ref().map(|(request, _)| request);
        if delivered.iter().any(|request| Some(request) != unswitched) {
            detail.notice = None;
        }
        for (request_id, sent) in settled {
            trial::input_answered(self, &key, &request_id, sent, cx);
        }
    }

    pub(super) fn sync_pending_for_machines(&mut self, cx: &mut App) -> bool {
        self.follow_said();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let now = Instant::now();
        let mut started_grace = false;
        let keys: Vec<(String, String)> = self.pending_inputs.keys().cloned().collect();
        for key in keys {
            let Some((_, session)) = live.machines.session(&key.0, &key.1) else {
                continue;
            };
            let busy = session.status == SessionStatus::Busy;
            let pending_count = session.pending_inputs;
            if let Some(list) = self.pending_inputs.get_mut(&key) {
                for p in list.iter_mut() {
                    if p.state == PendingState::Queued && pending_count == 0 && !busy {
                        p.state = PendingState::Sent;
                        p.while_working = false;
                        p.sent_at = Some(now);
                        started_grace = true;
                    } else if p.state == PendingState::Sent && !busy && p.sent_at.is_none() {
                        p.sent_at = Some(now);
                        started_grace = true;
                    }
                }
            }
        }
        self.settle_open_pending(cx);
        started_grace
    }

    pub(super) fn handle_input_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let sending = self.update_composer(cx, |composer| {
            let sending = &mut composer.sending_inputs;
            let at = sending.iter().position(|s| s.request_id == request_id)?;
            Some(sending.remove(at))
        });
        let Some(sending) = sending else {
            return;
        };
        let key = sending.key.clone();
        let session_busy = match &self.screen {
            Screen::Connected(live) => live
                .machines
                .session(&key.0, &key.1)
                .is_some_and(|(_, s)| s.status == SessionStatus::Busy),
            _ => false,
        };
        let is_open = self.detail_ref().is_some_and(|d| d.transcript().is_for(&key.0, &key.1));
        let of_page = trial::input_answered(self, &key, request_id, result.ok, cx);
        if result.ok {
            let shell = transcript_group::is_shell_input(&sending.text);
            let mut page = false;
            if let Some(list) = self.pending_inputs.get_mut(&key)
                && let Some(pending) = list.iter_mut().find(|p| p.request_id == request_id)
            {
                pending.settle(result.queued, shell, session_busy, Instant::now());
                page = pending.page;
            }
            if !is_open {
                self.update_composer(cx, |composer| {
                    if let Some(picks) = composer.kept_picks.get_mut(&key) {
                        picks.unapplied(&sending.picks, &result.unapplied);
                    }
                });
            }
            if is_open {
                // First: what the result says of an input already delivered stays to be read.
                self.settle_open_pending(cx);
                if let Some(detail) = self.detail_mut() {
                    detail.said(result, "");
                    detail.unswitched = (result.warning.clone())
                        .filter(|_| gasho_gpui::trial::PROMPT_TOOLS && !result.unapplied.is_empty())
                        .map(|why| (request_id.to_owned(), why.into()));
                    detail.picks.unapplied(&sending.picks, &result.unapplied);
                }
                // Sent from an earlier page, the latest is shown (its own page showed as it was sent).
                if !page {
                    self.go_page(usize::MAX, cx);
                }
            }
            self.schedule_pending_cleanup(cx);
            return;
        }
        if let Some(list) = self.pending_inputs.get_mut(&key) {
            list.retain(|p| p.request_id != request_id);
            if list.is_empty() {
                self.pending_inputs.remove(&key);
            }
        }
        // What was not written in the box does not go there.
        if of_page {
            trial::input_refused(self, result, cx);
            return;
        }
        // Everything is put back, so that nothing typed is lost: the text into an empty box, the files where none are.
        if is_open {
            let composing = self.message_box(cx).read(cx).is_composing();
            let empty = self.message_box(cx).read(cx).text().is_empty() && !composing;
            if empty {
                self.message_box(cx)
                    .update(cx, |input, cx| input.set_text(&sending.typed, cx));
            }
            if let Some(detail) = self.detail_mut() {
                // What was typed since is not the goal.
                if empty {
                    detail.picks.goal = sending.picks.goal.or(detail.picks.goal);
                }
                if detail.attachments.is_empty() {
                    detail.attachments = sending.attachments;
                    detail.attachment_thumbs = sending.thumbs;
                }
                // A command put back opens no "/" list, which would be over what the bubble says of it.
                detail
                    .slash_list
                    .close_at(slash::query(&sending.typed).map(str::to_owned));
                detail.said(result, i18n::text("app-not-sent"));
                detail.attach_error = None;
            }
            cx.notify();
        } else {
            self.update_composer(cx, |composer| {
                let draft = composer.drafts.entry(key.clone()).or_insert_with(|| Draft {
                    text: String::new(),
                    attachments: AttachmentQueue::default(),
                    thumbs: HashMap::new(),
                });
                if draft.text.is_empty() {
                    draft.text = sending.typed;
                    if sending.picks.goal.is_some() {
                        composer.kept_picks.entry(key).or_default().goal = sending.picks.goal;
                    }
                }
                if draft.attachments.is_empty() {
                    draft.attachments = sending.attachments;
                    draft.thumbs = sending.thumbs;
                }
            });
            self.notice = Some(failed(&i18n::text("app-send-failed"), result));
        }
    }

    /// Lets the card whose answer went as the request `request_id` send again once [`ANSWERED_FOR`] has passed.
    pub(super) fn forget_answered(request_id: String, cx: &mut Context<Self>) {
        let at = trial::Conversation::now();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED_FOR).await;
            this.update(cx, |this, cx| {
                at.on(this, |this| {
                    let Some(detail) = this.detail_mut() else {
                        return;
                    };
                    let sent = |a: &Answer| matches!(a, Answer::Sent { request_id: r } if *r == request_id);
                    if detail.answers.values().any(sent) {
                        detail.answers.retain(|_, a| !sent(a));
                        cx.notify();
                    }
                });
            })
            .ok();
        })
        .detach();
    }

    /// Forgets the transcripts kept for a session no longer open once [`KEEP_HIDDEN`] has passed.
    pub(super) fn forget_hidden_later(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(KEEP_HIDDEN + Duration::from_millis(50))
                .await;
            this.update(cx, |this, _| {
                if let Screen::Connected(live) = &mut this.screen {
                    live.hidden.expire(Instant::now());
                }
            })
            .ok();
        })
        .detach();
    }

    /// The work going on in the open session, as its screen shows it under the transcript.
    pub(super) fn shown_working(&self) -> Option<Working> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if !matches!(live.route, Route::Session { .. }) || !matches!(live.link, Link::Online) {
            return None;
        }
        let detail = live.detail.as_ref()?;
        let (machine, session) = live.open_session()?;
        working::shown(machine, session, &live.machines.events, &detail.transcript().entries)
    }

    pub(super) fn sync_working(&mut self, cx: &mut Context<Self>) -> Option<Working> {
        let working = self.shown_working();
        if let Screen::Connected(live) = &mut self.screen
            && matches!(live.route, Route::Session { .. })
        {
            let online = detail::offline(live).is_none();
            if let Some(detail) = &mut live.detail {
                let rows = working.as_ref().map_or(0, |work| 1 + u8::from(work.tool.is_some()));
                // As the working server goes or comes back, the conversation stays where it is read.
                let turned = std::mem::replace(&mut detail.working_online, online) != online;
                if rows != detail.working_rows && !turned && detail.near_end() {
                    detail.scroll_to_bottom();
                }
                detail.working_rows = rows;
            }
        }
        self.tick_each_second(timed(working.as_ref()), cx);
        working
    }

    /// Why the open session's page does not show it, if it does not; while it says the session is starting, it is drawn
    /// again once that is no longer so, as gasho-web's `useNow(1_000)` draws it again.
    pub(super) fn session_not_shown(&mut self, cx: &mut Context<Self>) -> Option<pages::NotShown> {
        let now = cx.background_executor().now();
        let why = match &self.screen {
            Screen::Connected(live) if matches!(live.route, Route::Session { .. }) => live.not_shown(now),
            _ => None,
        };
        match &why {
            Some(pages::NotShown::Starting(left)) => {
                let left = *left;
                self.starting_tick.get_or_insert_with(|| {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(left).await;
                        this.update(cx, |this, cx| {
                            this.starting_tick = None;
                            cx.notify();
                        })
                        .ok();
                    })
                });
            }
            _ => self.starting_tick = None,
        }
        why
    }

    /// While the open session's footer shows the limits of a Claude.ai plan, asks for them each [`USAGE_ASK_EVERY`]
    /// (gasho-web's `useUsageReads`), for them to stay as new as the footer, or its details while open, may show them.
    pub(super) fn ask_usage_each_minute(&mut self, cx: &mut Context<Self>) {
        let reads = matches!(&self.screen, Screen::Connected(live)
            if matches!(live.route, Route::Session { .. }) && (live.reads_usage() || live.reads_agy_usage()));
        if !reads {
            self.usage_tick = None;
            return;
        }
        self.usage_tick.get_or_insert_with(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(USAGE_ASK_EVERY).await;
                this.update(cx, |this, cx| {
                    this.usage_tick = None;
                    let max_age_ms = if this.popover == Some(Popover::Usage) {
                        USAGE_DETAILS_MAX_AGE_MS
                    } else {
                        USAGE_MAX_AGE_MS
                    };
                    if let Screen::Connected(live) = &mut this.screen {
                        live.read_usage(max_age_ms);
                    }
                    // Drawn again, to wait for the next minute.
                    cx.notify();
                })
                .ok();
            })
        });
    }

    /// Waits for the next second of the work going on, while it says how long it has been going on (`timed`).
    pub(super) fn tick_each_second(&mut self, timed: bool, cx: &mut Context<Self>) {
        let waits = self.transcript_view.read(cx).working_tick.is_some();
        if timed && waits {
            return;
        }
        let tick = timed.then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                this.update(cx, |this, cx| this.tick_working(cx)).ok();
            })
        });
        self.transcript_view.update(cx, |view, _| view.working_tick = tick);
    }

    /// Runs pending cleanup once [`SENT_GRACE`] elapses so expired pending bubbles vanish even if no WS event arrives.
    pub(super) fn schedule_pending_cleanup(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(SENT_GRACE + Duration::from_millis(50))
                .await;
            this.update(cx, |this, cx| {
                let open = match &this.screen {
                    Screen::Connected(live) => live.detail.as_ref().map(|d| d.transcript()),
                    _ => None,
                };
                let mut changed = false;
                this.pending_inputs.retain(|key, list| {
                    let before = list.len();
                    match open.filter(|t| t.is_for(&key.0, &key.1)) {
                        Some(transcript) => {
                            settle_pending_list(list, transcript);
                        }
                        None => list.retain(|p| p.sent_at.is_none_or(|at| at.elapsed() < SENT_GRACE)),
                    }
                    changed |= list.len() != before;
                    !list.is_empty()
                });
                if changed {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether the open session is one started from Gasho and working.
    pub(super) fn open_busy(&self) -> bool {
        match &self.screen {
            Screen::Connected(live) => live
                .open_session()
                .is_some_and(|(_, s)| s.managed && s.status == SessionStatus::Busy),
            _ => false,
        }
    }

    /// The round button of the message box: sends, or with nothing written (and no attachments) while the session works, stops it.
    pub(super) fn send_or_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let attachments_len = self.detail_ref().map_or(0, |d| d.attachments.len());
        if attachment::is_stop_shown(self.open_busy(), true, &self.value(INPUT, cx), attachments_len) {
            self.interrupt(cx);
        } else {
            self.send_written(window, cx);
        }
    }

    /// Sends what is written in the message box, or does it where it is a command the box does itself.
    pub(super) fn send_written(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !trial::take_command(self, window, cx) {
            self.send_input(cx);
        }
    }

    /// Whether the message box holds a shell command ("!") that the open session's agent runs.
    pub(super) fn shell_input_open(&self, cx: &gpui::App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        live.open_session().is_some_and(|(m, s)| s.allows_shell(m))
            && transcript_group::is_shell_input(self.message_box(cx).read(cx).text())
    }

    /// Whether the currently open session accepts file attachments, where its box is shown: on its screen, on the
    /// Reactions', or on Just Chat's.
    pub(super) fn can_attach_open(&self) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let shown = match live.route {
            Route::Session { .. } => true,
            Route::Automations => self.reactions.conversation_visible(live, self.sidebar.narrow),
            Route::JustChat => just_chat::conversation_visible(live),
            _ => false,
        };
        shown
            && live
                .open_session()
                .is_some_and(|(m, s)| s.managed && m.connected && attachment::allows_attachments(m, s))
    }

    pub(super) fn next_op_id(&mut self) -> u64 {
        self.next_file_op += 1;
        self.next_file_op
    }

    /// Opens the OS file dialog to attach one or more files to the open session.
    pub(super) fn pick_attachments(&mut self, cx: &mut Context<Self>) {
        if !self.can_attach_open() {
            return;
        }
        let Some((machine, session_id)) = self
            .detail_ref()
            .map(|d| (d.transcript().machine.clone(), d.transcript().session_id.clone()))
        else {
            return;
        };
        let shell = self.shell_input_open(cx);
        if shell {
            self.say_attach_error(i18n::text("composer-attach-shell").into(), cx);
            return;
        }
        if self
            .detail_ref()
            .is_some_and(|d| d.attachments.len() >= attachment::MAX_FILES)
        {
            self.say_attach_error(attachment::too_many_files().into(), cx);
            return;
        }
        self.pick_files(machine, session_id, cx);
    }

    /// Asks which files to attach, in the OS's dialog.
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn pick_files(&mut self, machine: String, session_id: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(i18n::text("app-attach-pick").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if !this
                    .detail_ref()
                    .is_some_and(|d| d.transcript().is_for(&machine, &session_id))
                {
                    return;
                }
                match result {
                    Ok(Some(paths)) if !paths.is_empty() && this.can_attach_open() => this.attach_paths(paths, cx),
                    Ok(_) => {}
                    Err(e) => {
                        if let Some(detail) = this.detail_mut() {
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-attach-pick-failed", [error]).into());
                            cx.notify();
                        }
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Handles OS drag-and-drop paths onto the open session window.
    pub(super) fn drop_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() || !self.can_attach_open() {
            return;
        }
        self.attach_paths(paths, cx);
    }

    /// Reads local files off the UI thread (respecting remaining count/size budgets before buffering) and queues them.
    pub(super) fn attach_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some((machine, session_id, existing_count, existing_bytes, existing_dedup)) = self.detail_ref().map(|d| {
            (
                d.transcript().machine.clone(),
                d.transcript().session_id.clone(),
                d.attachments.len(),
                d.attachments.total_bytes(),
                d.attachments
                    .items()
                    .iter()
                    .filter_map(|f| f.dedup.clone())
                    .collect::<Vec<_>>(),
            )
        }) else {
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let (accepted, pre_errors) =
                attachment::read_local_batch(&paths, existing_count, existing_bytes, &existing_dedup);
            let loaded: Vec<(IncomingFile, Option<Arc<gpui::RenderImage>>)> = accepted
                .into_iter()
                .map(|mut file| {
                    let thumb = decode_thumbnail(file.mime.as_deref(), &mut file.bytes, &svg_renderer);
                    (file, thumb)
                })
                .collect();
            (loaded, pre_errors)
        });
        cx.spawn(async move |this, cx| {
            let (loaded, pre_errors) = work.await;
            this.update(cx, |this, cx| {
                this.finish_attach(&machine, &session_id, loaded, pre_errors, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Attaches images pasted from the clipboard into the open session, checking budgets before decoding thumbnails.
    pub(super) fn paste_images(&mut self, images: Vec<gpui::Image>, cx: &mut Context<Self>) {
        if images.is_empty() || !self.can_attach_open() {
            return;
        }
        let Some((machine, session_id, existing_count, existing_bytes)) = self.detail_ref().map(|d| {
            (
                d.transcript().machine.clone(),
                d.transcript().session_id.clone(),
                d.attachments.len(),
                d.attachments.total_bytes(),
            )
        }) else {
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let mut count = existing_count;
            let mut total_bytes = existing_bytes;
            let mut accepted = Vec::new();
            let mut pre_errors = Vec::new();
            for mut image in images {
                let ext = image_extension(image.format);
                let size = image.bytes.len();
                if size > attachment::MAX_FILE_BYTES {
                    pre_errors.push(attachment::too_large(&format!("image.{ext}")));
                    continue;
                }
                if count >= attachment::MAX_FILES {
                    pre_errors.push(attachment::too_many_files());
                    continue;
                }
                if total_bytes.saturating_add(size) > attachment::MAX_TOTAL_BYTES {
                    pre_errors.push(attachment::too_large_together());
                    continue;
                }
                let mime = image.format.mime_type().to_owned();
                let thumb = decode_thumbnail(Some(&mime), &mut image.bytes, &svg_renderer);
                count += 1;
                total_bytes += size;
                accepted.push((ext, mime, image.bytes, thumb));
            }
            (accepted, pre_errors)
        });
        cx.spawn(async move |this, cx| {
            let (decoded, pre_errors) = work.await;
            this.update(cx, |this, cx| {
                let Some(detail) = this.detail_ref() else {
                    return;
                };
                if !detail.transcript().is_for(&machine, &session_id) {
                    return;
                }
                let mut names_taken: HashSet<String> =
                    detail.attachments.items().iter().map(|f| f.name.clone()).collect();
                let mut loaded = Vec::with_capacity(decoded.len());
                for (ext, mime, bytes, thumb) in decoded {
                    let mut name = format!("image.{ext}");
                    if names_taken.contains(&name) {
                        let mut n = 2usize;
                        loop {
                            let candidate = format!("image-{n}.{ext}");
                            if !names_taken.contains(&candidate) {
                                name = candidate;
                                break;
                            }
                            n += 1;
                        }
                    }
                    names_taken.insert(name.clone());
                    loaded.push((
                        IncomingFile {
                            name,
                            mime: Some(mime),
                            dedup: None,
                            bytes,
                        },
                        thumb,
                    ));
                }
                this.finish_attach(&machine, &session_id, loaded, pre_errors, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn finish_attach(
        &mut self,
        machine: &str,
        session_id: &str,
        loaded: Vec<(IncomingFile, Option<Arc<gpui::RenderImage>>)>,
        pre_errors: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let can_attach = self.can_attach_open();
        if !self
            .detail_ref()
            .is_some_and(|d| d.transcript().is_for(machine, session_id))
        {
            return;
        }
        if !can_attach {
            self.say_attach_error(i18n::text("app-attach-unavailable").into(), cx);
            return;
        }
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let mut new_thumbs = Vec::new();
        let mut combined_errors = pre_errors;
        for (file, thumb) in loaded {
            let outcome = detail.attachments.add_incoming(vec![file], Vec::new(), false);
            if let Some(id) = outcome.added_ids.first().copied()
                && let Some(thumb) = thumb
            {
                detail.attachment_thumbs.insert(id, thumb.clone());
                new_thumbs.push(thumb);
            }
            if let Some(err) = outcome.error {
                combined_errors.push(err);
            }
        }
        self.images.extend(new_thumbs);
        if let Some(error) = attachment::summarize_problems(&combined_errors) {
            self.say_attach_error(error.into(), cx);
        }
        self.composer_shows(cx);
    }

    /// The conversation was clicked: the message box is left ([`Detail::left_box`]).
    pub(super) fn leave_box(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && !detail.left_box
        {
            detail.left_box = true;
            self.composer_shows(cx);
        }
    }

    /// The focus is within the message box as gasho-web's `focus-within` takes it, in its field or on a button of its
    /// toolbar, and the box was not left for the conversation since.
    pub(super) fn focus_within_box(&self, window: &Window, cx: &App) -> bool {
        (self.focus(INPUT, cx).is_focused(window) || self.composer.read(cx).toolbar_focus.has(window))
            && self.detail_ref().is_some_and(|detail| !detail.left_box)
    }

    /// The message box was clicked or typed in again: what was picked of the conversation is let go of, as a page's
    /// text is once the focus goes to a field.
    pub(super) fn back_in_box(&mut self, cx: &mut Context<Self>) {
        self.let_go_of_text(cx);
        self.let_go_of_card(cx);
        self.let_go_of_file_text(cx);
        if let Some(detail) = self.detail_mut()
            && detail.left_box
        {
            detail.left_box = false;
            self.composer_shows(cx);
        }
    }

    /// A press in the conversation starts picking its text there (a word with two clicks, a paragraph with three), or
    /// with Shift, moves the pick's end there. The terminal gives up the focus to the window, as to a page's text
    /// pressed, for Ctrl+C to copy what is picked and not to interrupt, and a table in the file panel, for it not to
    /// copy its cell; what else has it keeps it, as what is pressed may have just taken it (a field, a link).
    pub(super) fn press_text(&mut self, event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if trial::press_beside_plugin_views(self, event.click_count, cx) {
            return;
        }
        let Some(detail) = self.detail_ref() else {
            return;
        };
        if detail
            .text_picks
            .press(event.position, event.modifiers.shift, event.click_count)
        {
            self.parts.picked.update(cx, |_, cx| cx.notify());
        }
        // Drawn without its rows out of view, it goes on with those that the pick, or the focus just given, needs.
        if let Some(conversation) = detail.text_picks.drawn_in_part() {
            App::notify(cx, conversation);
        }
        if self.keys_go_out(window, cx) || trial::file_text_focused(self, window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// The pick of the conversation's text let go of: the plugins' views offered for it (the trial feature
    /// wasm-plugins).
    pub(super) fn release_text(&mut self, event: &gpui::MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = event.position;
        let in_part = (self.detail_ref().map(|detail| detail.text_picks.clone()))
            .filter(|picks| picks.picked() && picks.drawn_in_part().is_some());
        let Some(picks) = in_part else {
            trial::text_picked(self, at, cx);
            return;
        };
        // The rows between the pick's ends are drawn in the next frame, after which what is picked is known: unless
        // something else is by then, or another conversation is open.
        let turn = picks.turn();
        cx.on_next_frame(window, move |_, window, cx| {
            cx.on_next_frame(window, move |root, _, cx| {
                let open = (root.detail_ref()).is_some_and(|detail| detail.text_picks.place() == picks.place());
                if open && picks.turn() == turn {
                    trial::text_picked(root, at, cx);
                }
            });
        });
    }

    /// A press out of the conversation lets go of what was picked of it, as a press elsewhere in a page does.
    pub(super) fn press_out_of_text(&mut self, event: &gpui::MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == gpui::MouseButton::Left {
            self.let_go_of_text(cx);
        }
    }

    pub(super) fn let_go_of_text(&mut self, cx: &mut Context<Self>) {
        if self.detail_ref().is_some_and(|detail| detail.text_picks.clear()) {
            self.parts.picked.update(cx, |_, cx| cx.notify());
        }
    }

    /// Says why files were not attached or sent, in the bubble over the message box.
    pub(super) fn say_attach_error(&mut self, error: SharedString, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.attach_error = Some(error);
            self.composer_shows(cx);
        }
    }

    pub(super) fn remove_attachment(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.attachments.remove(id);
            detail.attachment_thumbs.remove(&id);
            detail.attach_error = None;
        }
        self.composer_shows(cx);
    }

    /// Prompts for a local destination and downloads a `SendUserFile` file from gasho-hub's `/media/`.
    pub(super) fn save_sent_file(&mut self, path: String, cx: &mut Context<Self>) {
        let name = attachment::remote_file_name(&path).to_owned();
        self.save_file_as(path, name, cx);
    }

    /// As [`Self::save_sent_file`], of any file `/media/` reads, its destination first called `suggested`.
    pub(super) fn save_file_as(&mut self, path: String, suggested: String, cx: &mut Context<Self>) {
        let op_id = self.next_op_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine_info, _)) = live.open_session() else {
            return;
        };
        if !machine_info.connected {
            return;
        }
        let Some(connected) = self.connection.connected() else {
            return;
        };
        let server = connected.server.clone();
        let device = connected.device.clone();
        let Some(detail) = &mut live.detail else {
            return;
        };
        if detail.saving_file.is_some() {
            return;
        }
        let machine = detail.transcript().machine.clone();
        let session_id = detail.transcript().session_id.clone();
        detail.saving_file = Some((op_id, path.clone()));
        detail.error = None;
        detail.notice = None;
        cx.notify();
        let file = SentFile {
            op_id,
            server,
            device,
            machine,
            session_id,
            path,
            suggested,
        };
        self.keep_sent_file(file, cx);
    }

    /// Asks where to keep `file` in the OS's dialog, and downloads it there.
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn keep_sent_file(&mut self, file: SentFile, cx: &mut Context<Self>) {
        let SentFile {
            op_id,
            server,
            device,
            machine,
            session_id,
            path,
            suggested,
        } = file;
        let agent = self.download_agent.clone();
        let (from_machine, from_session) = (machine.clone(), session_id.clone());
        self.keep_as(
            op_id,
            machine,
            session_id,
            suggested,
            move |dest| async move {
                hub::download_media(&agent, &server, &device, &from_machine, &from_session, &path, &dest).await
            },
            cx,
        );
    }

    /// Prompts for a local destination, first called `suggested`, and has `save` write a file there. `path` is what the
    /// file is known by while it is saved.
    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
    pub(super) fn save_as(
        &mut self,
        path: String,
        suggested: String,
        save: impl FnOnce(&std::path::Path) -> Result<u64, hub::Error> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let op_id = self.next_op_id();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if detail.saving_file.is_some() {
            return;
        }
        let machine = detail.transcript().machine.clone();
        let session_id = detail.transcript().session_id.clone();
        detail.saving_file = Some((op_id, path));
        detail.error = None;
        detail.notice = None;
        cx.notify();
        self.keep_as(
            op_id,
            machine,
            session_id,
            suggested,
            move |dest| async move { save(&dest) },
            cx,
        );
    }

    /// Asks where to keep a file in the OS's dialog, first called `suggested`, and has `work` write it there, as the
    /// save `op_id` of the session `session_id` on `machine`.
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn keep_as<F>(
        &mut self,
        op_id: u64,
        machine: String,
        session_id: String,
        suggested: String,
        work: impl FnOnce(PathBuf) -> F + 'static,
        cx: &mut Context<Self>,
    ) where
        F: std::future::Future<Output = Result<u64, hub::Error>> + Send + 'static,
    {
        let dir = default_download_dir();
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(dest))) => dest,
                Ok(Ok(None)) | Err(_) => {
                    this.update(cx, |this, cx| {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript().is_for(&machine, &session_id)
                            && detail.saving_file.as_ref().is_some_and(|(id, _)| *id == op_id)
                        {
                            detail.saving_file = None;
                            cx.notify();
                        }
                    })
                    .ok();
                    return;
                }
                Ok(Err(e)) => {
                    this.update(cx, |this, cx| {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript().is_for(&machine, &session_id)
                            && let Some((_, path)) = detail.saving_file.take_if(|(id, _)| *id == op_id)
                        {
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-save-where-failed", [error]).into());
                            trial::told_of_file(detail, &path);
                            cx.notify();
                        }
                    })
                    .ok();
                    return;
                }
            };
            let result = cx.background_executor().spawn(work(picked.clone())).await;
            this.update(cx, |this, cx| {
                if let Some(detail) = this.detail_mut()
                    && detail.transcript().is_for(&machine, &session_id)
                    && let Some((_, path)) = detail.saving_file.take_if(|(id, _)| *id == op_id)
                {
                    match result {
                        Ok(_) => {
                            detail.error = None;
                            let path = ("path", picked.display().to_string().into());
                            detail.notice = Some(i18n::text_with("app-file-saved", [path]).into());
                        }
                        Err(e) => {
                            detail.notice = None;
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-file-not-saved", [error]).into());
                        }
                    }
                    trial::told_of_file(detail, &path);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn answer(&mut self, permission_id: &str, decision: PermissionDecision, cx: &mut Context<Self>) {
        self.answer_with(permission_id, decision, None, None, None, cx);
    }

    pub(super) fn answer_with(
        &mut self,
        permission_id: &str,
        decision: PermissionDecision,
        answers: Option<Vec<QuestionAnswer>>,
        mode: Option<PlanMode>,
        message: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        // Not while the working server is offline (gasho-web's `disabled`).
        if !live.open_session().is_some_and(|(machine, session)| {
            machine.connected
                && session
                    .permission_requests
                    .iter()
                    .any(|request| request.id == permission_id && request.unanswerable_reason().is_none())
        }) {
            return;
        }
        if detail.answer_held(permission_id) {
            return;
        }
        let pressed = match (decision, mode, message.is_some()) {
            (PermissionDecision::Allow, Some(PlanMode::Auto), _) => Pressed::Auto,
            (PermissionDecision::Allow, Some(PlanMode::Default), _) => Pressed::Default,
            (PermissionDecision::Allow, None, _) => Pressed::Allow,
            (PermissionDecision::Always, ..) => Pressed::Always,
            (PermissionDecision::Deny, _, true) => Pressed::Revise,
            (PermissionDecision::Deny, _, false) => Pressed::Deny,
        };
        let message = ClientToHub::PermissionAnswer {
            request_id: request_id.clone(),
            machine: detail.transcript().machine.clone(),
            session_id: detail.transcript().session_id.clone(),
            permission_id: permission_id.to_owned(),
            decision,
            answers,
            mode,
            message,
        };
        let answer = match live.send(&message) {
            Ok(()) => Answer::Sending { request_id, pressed },
            Err(e) => Answer::Failed(e.to_string().into()),
        };
        if let Some(detail) = &mut live.detail {
            detail.answers.insert(permission_id.to_owned(), answer);
        }
        cx.notify();
    }
}
