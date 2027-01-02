// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! State transitions on `Detail` and `Live`.

use super::*;

impl Detail {
    /// The control of a card of questions that has the focus, and the list of its questions when it is in it.
    pub(super) fn focused_question(&self, window: &Window) -> Option<QuestionFocus<'_>> {
        self.forms
            .iter()
            .filter_map(|form| form.question.as_ref())
            .find_map(|controls| {
                let in_list = (controls.options.iter().flatten())
                    .chain(&controls.others)
                    .chain(&controls.text)
                    .find(|focus| focus.handle.is_focused(window))
                    .map(|focus| (focus, Some(&controls.scroll)));
                in_list.or_else(|| {
                    [&controls.stop, &controls.answer]
                        .into_iter()
                        .find(|focus| focus.handle.is_focused(window))
                        .map(|focus| (focus, None))
                })
            })
    }

    /// Forgets what is waiting for an answer the lost connection will not bring, saying so when there was any.
    pub(super) fn new(machine: &str, session_id: &str, awaiting: bool) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            conversation: Conversation::new(Transcript::new(machine, session_id)),
            prepend_anchor: Cell::new(None),
            attachments: AttachmentQueue::default(),
            attachment_thumbs: HashMap::new(),
            saving_file: None,
            answers: HashMap::new(),
            forms: vec![],
            permission_scroll: ScrollHandle::new(),
            background_scroll: ScrollHandle::new(),
            stops: tab_stops::Stops::default(),
            over: tab_stops::Stops::default(),
            viewer_stops: tab_stops::Stops::default(),
            viewer_opener: None,
            #[cfg(feature = "canary")]
            viewing_now: Rc::default(),
            marks: tab_stops::Stops::default(),
            figures: tab_stops::Stops::default(),
            interrupting: None,
            awaiting,
            notice: None,
            unswitched: None,
            error: None,
            scroll: ScrollHandle::new(),
            read_above: Cell::new(None),
            scrolled: 0,
            glide: Rc::default(),
            to_latest_drawn: Cell::default(),
            working_rows: 0,
            working_online: true,
            sent_prompts_scroll: ScrollHandle::new(),
            sent_highlight: None,
            sent_center: Rc::default(),
            jumping: None,
            composer_height: px(0.),
            composer_online: true,
            offline_room: Rc::default(),
            toggled: Versioned::default(),
            media: media::Images::of(machine, session_id),
            misnamed: HashSet::new(),
            cwd: None,
            reading: Reading::default(),
            github_refs: Rc::default(),
            ref_avatars: Rc::default(),
            asked_avatars: HashSet::new(),
            picks: Picks::default(),
            models_more: false,
            history: History::default(),
            skills: None,
            skills_at: None,
            skills_request: None,
            skills_error: None,
            attach_error: None,
            left_box: false,
            sent_unknown: false,
            closed_state: None,
            last_said: RefCell::default(),
            seen_state: None,
            slash_list: suggestions::slash_rows(),
            slash_scroll: ScrollHandle::new(),
            emoji_list: suggestions::emoji_rows(),
            emoji_scroll: ScrollHandle::new(),
            viewer: None,
            attached: None,
            stopping: None,
            stop_said: None,
            background_open: true,
            send_hovered: false,
            waking: None,
            wake_error: None,
            copied: None,
            copied_until: None,
            open_next: None,
            paging: session_pages::Paging::default(),
            cancelling: None,
            #[cfg(feature = "canary")]
            send_at: None,
            #[cfg(feature = "canary")]
            scheduling: Vec::new(),
            #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
            file_viewing: file_viewer::FileViewing::default(),
            #[cfg(feature = "canary")]
            playbacks: animated_image::Playbacks::default(),
            #[cfg(feature = "canary")]
            send_tick: None,
            #[cfg(feature = "canary")]
            handoff: composer::handoff::Card::default(),
            transcript_cache: detail::TranscriptCache::default(),
            reply_cards: reply_card::Cards::default(),
            text_picks: conversation_pick::TextPicks::default(),
            row_heights: detail::rows_in_view::RowHeights::default(),
            card_picks: conversation_pick::TextPicks::default(),
        }
    }

    /// The button of the card of `permission_id` that opens the field of what to change, or of why it is refused.
    pub(super) fn revise_stop(&self, permission_id: &str, cx: &App) -> tab_stops::Stop {
        (self.over).stop_in(format!("revise-{permission_id}"), &self.permission_scroll, cx)
    }

    /// Whether an image or a file is open over the whole window.
    pub(super) fn viewing(&self) -> bool {
        self.viewer.is_some() || self.attached.is_some() || trial::viewing_file(self)
    }

    /// Closes the image or the file open over the whole window.
    pub(super) fn stop_viewing(&mut self) {
        self.viewer = None;
        self.attached = None;
        trial::close_file(self);
        #[cfg(feature = "canary")]
        {
            self.viewing_now = Rc::default();
        }
    }

    /// Scrolls the transcript to its end, as it is laid out next.
    pub(super) fn scroll_to_bottom(&mut self) {
        self.scroll.scroll_to_bottom();
        self.scrolled += 1;
    }

    /// Scrolls the transcript smoothly to where its end is now, as a browser scrolls by `behavior: "smooth"`; at once
    /// where the OS asks for less motion, as gasho-web scrolls by `behavior: "auto"` there.
    pub(super) fn glide_to_end(&mut self, now: Instant, reduced: bool) {
        self.jumping = None;
        if reduced {
            self.glide.set(None);
            self.scroll_to_bottom();
            return;
        }
        let from = self.scroll.offset().y;
        let to = -self.scroll.max_offset().y;
        self.glide.set(Some(detail::Glide::new(from, to, now)));
        self.scrolled += 1;
    }

    /// Scrolls the transcript to the message sent at `row`, as gasho-web's `scrollToSent`: smoothly, or at once where
    /// the OS asks for less motion. Nothing scrolls when it is there already. `covered`: how much of the transcript's top
    /// is under the header.
    pub(super) fn scroll_to_sent(&mut self, row: usize, covered: Pixels, now: Instant, reduced: bool) {
        let Some(bounds) = self.scroll.bounds_for_item(row) else {
            return;
        };
        let offset = self.scroll.offset();
        let top = bounds.top() - self.scroll.bounds().top() - covered;
        let to = detail::sent_offset(top, self.scroll.max_offset().y);
        if (to - offset.y).abs() < px(1.) {
            return;
        }
        if reduced {
            self.glide.set(None);
            self.scroll.set_offset(gpui::point(offset.x, to));
        } else {
            self.glide.set(Some(detail::Glide::new(offset.y, to, now)));
            self.jumping = Some(row);
        }
    }

    /// Whether the transcript is scrolled near its end, so that it follows what comes.
    pub(super) fn near_end(&self) -> bool {
        // On its way to a message sent, as gasho-web's `jumpGoesOn`: its first frames are still near the end, where what
        // comes would take it back.
        if self.jumping.is_some() && self.glide.get().is_some() {
            return false;
        }
        let scroll = &self.scroll;
        scroll.offset().y <= -scroll.max_offset().y + px(FOLLOW)
    }

    pub(super) fn can_load_older(&self) -> bool {
        self.transcript().loaded && self.transcript().start > 0 && self.awaited().is_none()
    }

    pub(super) fn should_prefetch_older(&self) -> bool {
        self.can_load_older()
            && self.not_read(Page::Older).is_none()
            && detail::near_transcript_top(self.scroll.offset().y, self.scroll.bounds().size.height)
    }

    /// An input whose result was lost is not said here: it is kept to put back ([`Unsent`]).
    pub(super) fn connection_lost(&mut self) {
        let waited = self.awaited() == Some(Page::Latest)
            || self.answers.values().any(|a| matches!(a, Answer::Sending { .. }))
            || self.interrupting.is_some()
            || self.stopping.is_some()
            || self.waking.is_some()
            || self.cancelling.is_some()
            || self.history.resuming.is_some();
        #[cfg(feature = "canary")]
        let waited = !std::mem::take(&mut self.scheduling).is_empty() || waited;
        // Its card says it itself.
        #[cfg(feature = "canary")]
        self.handoff.connection_lost();
        self.answers.retain(|_, a| !matches!(a, Answer::Sending { .. }));
        self.interrupting = None;
        self.stopping = None;
        self.waking = None;
        self.cancelling = None;
        self.skills_request = None;
        self.history.connection_lost();
        if waited {
            self.notice = None;
            self.error = Some(result_lost().into());
        }
    }

    /// Whether the card of the request `permission_id` sends nothing now: while its answer is sent, and for
    /// [`ANSWERED_FOR`] once it was taken (gasho-web's `disabled`).
    pub(super) fn answer_held(&self, permission_id: &str) -> bool {
        self.answers
            .get(permission_id)
            .is_some_and(|a| !matches!(a, Answer::Failed(_)))
    }

    /// Whether something is written in the card of a permission request (an answer to a question, what to change in a
    /// plan, why a screen tool is refused) that was not taken yet.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn answer_written(&self, cx: &App) -> bool {
        self.forms
            .iter()
            .filter(|form| !matches!(self.answers.get(&form.permission_id), Some(Answer::Sent { .. })))
            .flat_map(|form| &form.fields)
            .any(|field| !field.read(cx).text().trim().is_empty())
    }

    /// What gasho-web says of a command's result under the box: the error as the working server gave it, else `failed`,
    /// or the warning.
    pub(super) fn said(&mut self, result: &CommandResult, failed: impl Into<SharedString>) {
        self.notice = None;
        self.error = None;
        if !result.ok {
            self.error = Some(result.error.clone().map_or_else(|| failed.into(), Into::into));
        } else if let Some(warning) = &result.warning {
            self.notice = Some(warning.clone().into());
        }
    }
}

impl Live {
    /// Whether the tabs' "+" starts a session from the page shown (gasho-web's `useWorktreeLaunching`).
    pub(super) fn tab_launching(&self) -> bool {
        self.tab_launch.as_ref().is_some_and(|l| l.page == self.route)
    }

    /// `route` opens: the "+"'s launch begun on another page is dropped (gasho-web's `dropHidden`).
    pub(super) fn drop_hidden_launch(&mut self, route: &Route) {
        self.tab_launch.take_if(|l| l.page != *route);
    }

    /// `to` opens in place of the page of the session removed: the "+"'s launch begun there goes on in it (gasho-web's
    /// `leaveRemovedSession`).
    pub(super) fn hand_tab_launch(&mut self, to: &Route) {
        if let Some(l) = self.tab_launch.as_mut().filter(|l| l.page == self.route) {
            l.page = to.clone();
            l.handed = true;
        }
    }

    pub(super) fn unread_for_open_session(&self) -> Vec<String> {
        let Some((machine, session_id)) = self.route.session_key() else {
            return vec![];
        };
        self.unread_of(machine, session_id).map(|n| n.id.clone()).collect()
    }

    /// Those of the subtask in the panel beside the open session: none while it waits for an answer, which would be
    /// missed once the panel is closed.
    pub(super) fn unread_for_subtask_beside(&self) -> Vec<String> {
        let Some((machine, session_id)) = trial::subtask_talk(&self.subtasks) else {
            return vec![];
        };
        if (self.machines.session(&machine, &session_id)).is_none_or(|(_, session)| asking(session)) {
            return vec![];
        }
        // gasho-daemon tells the notification of what it asks before it tells that it waits: `Machines::request_settled`
        // says when that is read.
        self.unread_of(&machine, &session_id)
            .filter(|n| n.kind != "permission")
            .map(|n| n.id.clone())
            .collect()
    }

    /// The notifications of the session not read yet.
    fn unread_of(&self, machine: &str, session_id: &str) -> impl Iterator<Item = &GashoNotification> {
        // A conversation keeps its notifications across /clear, which gives it a new session ID.
        let previous_ids = self
            .machines
            .session(machine, session_id)
            .map_or(&[][..], |(_, session)| session.previous_session_ids.as_slice());
        self.machines.notifications.iter().filter(move |n| {
            !n.read && n.machine == machine && (n.session_id == session_id || previous_ids.contains(&n.session_id))
        })
    }

    /// Whether Chat is offered (the sidebar's item, the palette's, and opening it): Just Chat is installed and
    /// enabled, as gasho-web shows an enabled plugin's sidebar items. Its page tells why a working server cannot start
    /// one.
    pub(super) fn has_chat(&self) -> bool {
        gasho_gpui::plugin::installed_builtin(
            &self.machines.plugins,
            gasho_gpui::just_chat::JustChat::ID,
            gasho_gpui::just_chat::JustChat::API,
        )
        .is_ok()
    }

    /// The open session as `machines` has it now: `None` once it is gone (or with no session open).
    pub(super) fn open_session(&self) -> Option<(&MachineInfo, &SessionInfo)> {
        let detail = self.detail.as_ref()?;
        self.machines
            .session(&detail.transcript().machine, &detail.transcript().session_id)
    }

    pub(super) fn removable_session_machine(&self) -> Option<&MachineInfo> {
        let (machine, session) = self.open_session()?;
        session.managed.then_some(machine)
    }

    pub(super) fn remove_unavailable(&self) -> Option<String> {
        match self.removable_session_machine() {
            Some(machine) => dialogs::session_actions_unavailable(machine),
            None => Some(i18n::text("app-palette-no-session").into()),
        }
    }

    pub(super) fn panel_machine_connected(&self) -> bool {
        let Route::Session { machine, .. } = &self.route else {
            return false;
        };
        self.machines.list.iter().any(|m| m.id == *machine && m.connected)
    }

    /// The images and the videos already read that new entries of `message` send again, perhaps changed under the same
    /// path.
    pub(super) fn resent_files(&self, message: &HubToClient) -> Vec<String> {
        let (
            Some(detail),
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            },
        ) = (&self.detail, message)
        else {
            return vec![];
        };
        if !detail.transcript().is_for(machine, session_id) {
            return vec![];
        }
        let new = entries.iter().filter(|e| !detail.transcript().shows(&e.uuid));
        new.flat_map(|e| &e.blocks)
            .flat_map(move |block| {
                let images = images_read_again(block).filter(move |path| detail.media.get(path).is_some());
                images.chain(trial::read_videos(detail, block))
            })
            .map(str::to_owned)
            .collect()
    }

    pub(super) fn connection_lost(&mut self, cx: &mut App) {
        self.machines.connection_lost();
        // The dialog open tells how it went.
        self.removing.clear();
        self.worktree_history.connection_lost();
        // gasho-web's HibernationNotice: a wake left without its answer is said in the session's note, not under the box.
        let wake_lost = match (&self.detail, self.open_session()) {
            (Some(detail), Some((_, session))) if detail.waking.is_some() => {
                Some(WakeError::new(result_lost().into(), session))
            }
            _ => None,
        };
        if let Some(detail) = &mut self.detail
            && wake_lost.is_some()
        {
            detail.waking = None;
            detail.wake_error = wake_lost;
        }
        self.detail_connection_lost();
        self.launch_connection_lost(cx);
        if let Some(dialog) = &mut self.overlay.as_mut(cx).dialog {
            dialog.connection_lost();
        }
        self.cloneable.connection_lost(Instant::now());
        trial::subtasks_lost(self);
    }

    /// Follows the open session in the list: asks for its transcript once a session opened as soon as it was started
    /// is listed.
    pub(super) fn follow_open_session(&mut self) {
        let cwd = self.open_session().map(|(_, s)| s.cwd.clone());
        let reading = (self.open_session()).map(|(machine, session)| Reading::of(machine, session));
        let listed = cwd.is_some();
        let Some(detail) = &mut self.detail else {
            return;
        };
        if listed && detail.cwd != cwd {
            detail.cwd = cwd;
        }
        if let Some(reading) = reading
            && detail.reading != reading
        {
            detail.reading = reading;
        }
        if listed && detail.awaiting {
            detail.awaiting = false;
            self.load(Page::Latest);
            self.read_extras(USAGE_MAX_AGE_MS);
        }
    }

    /// Tells gasho-hub which conversations are shown, when it was not told that yet: the open one, and those of the
    /// sessions the posts at work are in ([`Self::posts_at_work`]), those the plugins' views show, and the subtask's in
    /// the panel; it sends the appends of those only. Then asks for what is to be read of the posts' sessions.
    pub(super) fn sync_watch(&mut self) {
        let at_work = self.posts_at_work();
        let open =
            (self.detail.as_ref()).map(|d| (d.transcript().machine.as_str(), d.transcript().session_id.as_str()));
        let mut shown: Vec<(&str, &str)> = (open.into_iter())
            .chain(
                at_work
                    .iter()
                    .map(|(machine, session_id)| (machine.as_str(), session_id.as_str())),
            )
            .collect();
        let mut talks = trial::plugin_talks(&self.plugin_views);
        talks.extend(trial::subtask_talk(&self.subtasks));
        for (machine, session_id) in &talks {
            let talk = (machine.as_str(), session_id.as_str());
            if !shown.contains(&talk) {
                shown.push(talk);
            }
        }
        if let Some(message) = self.watching.tell(&shown)
            && self.send(&message).is_err()
        {
            self.watching.forget();
        }
        // Read once watched, so that nothing recorded in between is missed.
        for message in self.at_work.keep(&at_work) {
            if self.send(&message).is_err() {
                self.at_work.forget();
                break;
            }
        }
    }

    /// The sessions the posts of the Reaction whose conversation is open are at work in, while their working server is
    /// connected and lists them (gasho-web's `RunWorking`'s `listed`).
    pub(super) fn posts_at_work(&self) -> Vec<(String, String)> {
        let Some((machine, a)) = self.open_reaction().filter(|(m, _)| m.connected) else {
            return Vec::new();
        };
        (self.reaction_records.posts(&machine.id, &a.id).into_iter())
            .filter(|run| run.working())
            .filter_map(|run| run.session_id.as_deref())
            .filter(|&id| (machine.sessions.iter()).any(|s| s.session_id == id && s.managed))
            .map(|id| (machine.id.clone(), id.to_owned()))
            .collect()
    }

    /// Keeps the open session's transcript for a minute, as the session is left.
    pub(super) fn hide_detail(&mut self) -> bool {
        match self.detail.take() {
            Some(detail) => {
                #[cfg(feature = "canary")]
                self.handoffs_left
                    .extend(detail.handoff.left(detail.conversation.transcript()));
                self.hidden.hide(detail.conversation.into_transcript(), Instant::now());
                true
            }
            None => false,
        }
    }

    pub(super) fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        match &self.ws {
            Some((client, _)) => client.send(message),
            None => Err(Error::Other(not_connected().into())),
        }
    }

    /// Sends what `build` makes, made on the connection's thread ([`ws::Client::send_with`]).
    pub(super) fn send_with(&self, build: impl FnOnce() -> ClientToHub + Send + 'static) -> Result<(), Error> {
        match &self.ws {
            Some((client, _)) => client.send_with(build),
            None => Err(Error::Other(not_connected().into())),
        }
    }

    /// Asks for the usage of every account of the working servers that read it per account (only of `machine`, when
    /// given), for the account list and the launch's account picker: Antigravity's only where the list has their rows
    /// ([`accounts::unified()`]).
    pub(super) fn read_account_usage(&mut self, machine: Option<&str>) {
        let agy = accounts::unified();
        let messages: Vec<_> = self
            .machines
            .list
            .iter()
            .filter(|m| m.connected && m.can_read_account_usage && machine.is_none_or(|id| m.id == id))
            .flat_map(|m| {
                let agents = [CLAUDE, CODEX]
                    .into_iter()
                    .chain((agy && m.can_read_antigravity_usage).then_some(ANTIGRAVITY));
                agents.flat_map(move |agent| {
                    m.agent_accounts(agent)
                        .into_iter()
                        .flat_map(|a| &a.accounts)
                        .filter(|a| a.status == "available")
                        .map(move |a| ClientToHub::UsageGet {
                            machine: m.id.clone(),
                            max_age_ms: USAGE_MAX_AGE_MS,
                            agent: Some(agent),
                            account: Some(a.id.clone()),
                        })
                })
            })
            .collect();
        for message in &messages {
            self.send(message).ok();
        }
    }

    /// Asks for what the open session's screen shows besides its transcript: the skills of its Claude Code (unless
    /// read within [`SKILLS_FRESH`]) and the plan usage of its machine, when the machine can tell them.
    pub(super) fn read_extras(&mut self, max_age_ms: u64) {
        self.read_usage(max_age_ms);
        self.read_skills();
    }

    /// A session a start answered with, before its working server lists it (gasho-web's `rememberStarting`): only the
    /// starts' results tell a session.
    pub(super) fn remember_starting(&mut self, machine: &str, result: &CommandResult, now: Instant) {
        let Some(session_id) = result.session_id.as_ref().filter(|_| result.ok) else {
            return;
        };
        if self.machines.session(machine, session_id).is_some() {
            return;
        }
        self.starting.retain(|_, at| now.duration_since(*at) < STARTING_FOR);
        self.starting.insert((machine.to_owned(), session_id.clone()), now);
    }

    /// The sessions the working servers list are started: one of them missing later has ended (gasho-web's
    /// `forgetStarting`).
    pub(super) fn forget_listed_starting(&mut self) {
        let machines = &self.machines;
        self.starting
            .retain(|(machine, session_id), _| machines.session(machine, session_id).is_none());
    }

    /// Whether the working servers are not known, and are not waited for: the only list that came could not be read.
    pub(super) fn list_unknown(&self) -> bool {
        self.list_unread && !self.machines.received
    }

    /// Why the open session's page does not show it, if it does not (gasho-web's `SessionNotShown`): it is not listed, or
    /// Gasho did not start it. Before the first list of the working servers, nothing is known to be missing.
    pub(super) fn not_shown(&self, now: Instant) -> Option<pages::NotShown> {
        let detail = self.detail.as_ref().filter(|_| self.machines.received)?;
        let (machine_id, session_id) = (&detail.transcript().machine, &detail.transcript().session_id);
        let machine = self.machines.list.iter().find(|m| m.id == *machine_id);
        let session = machine.and_then(|m| m.sessions.iter().find(|s| s.session_id == *session_id));
        let starting = self
            .starting
            .get(&(machine_id.clone(), session_id.clone()))
            .and_then(|at| STARTING_FOR.checked_sub(now.duration_since(*at)))
            .filter(|left| !left.is_zero() && machine.is_some_and(|m| m.connected));
        match (session, starting) {
            (Some(session), _) if session.managed => None,
            (Some(_), _) => Some(pages::NotShown::NotGasho),
            (None, Some(left)) => Some(pages::NotShown::Starting(left)),
            (None, None) => Some(pages::NotShown::Missing(machine.map(|m| m.name.clone()))),
        }
    }

    /// Whether the open session's footer shows the limits of a Claude.ai plan that its machine can read: what gasho-web
    /// asks for the usage on.
    pub(super) fn reads_usage(&self) -> bool {
        self.open_session().is_some_and(|(machine, session)| {
            machine.connected && machine.can_read_usage && usage::on_claude_plan(machine, session)
        })
    }

    /// Whether the open session's footer shows the limits of its account of Antigravity, which its machine reads.
    pub(super) fn reads_agy_usage(&self) -> bool {
        self.open_session()
            .is_some_and(|(machine, session)| machine.connected && reads_agy_usage(machine, session))
    }

    /// Asks for the plan usage the open session's footer shows, unless gasho-hub knows it from within `max_age_ms`.
    pub(super) fn read_usage(&mut self, max_age_ms: u64) {
        if self.reads_agy_usage() {
            let Some((machine, session)) = self.open_session() else {
                return;
            };
            let message = ClientToHub::UsageGet {
                machine: machine.id.clone(),
                max_age_ms,
                agent: Some(ANTIGRAVITY),
                account: machine.account_of(session).map(str::to_owned),
            };
            self.send(&message).ok();
            return;
        }
        if !self.reads_usage() {
            return;
        }
        let Some((machine, session)) = self.open_session() else {
            return;
        };
        let id = machine.id.clone();
        // The usage of the account the session runs with, where it can be read; else the default account's.
        // gasho-web's `readsAccountUsage`.
        let account = session.account.clone().filter(|_| machine.can_read_account_usage);
        self.send(&ClientToHub::UsageGet {
            machine: id,
            max_age_ms,
            agent: account.is_some().then_some(CLAUDE),
            account,
        })
        .ok();
    }

    /// Asks for the skills of the open session's Claude Code, unless they are being read or were read within
    /// [`SKILLS_FRESH`].
    pub(super) fn read_skills(&mut self) {
        let Some((machine, session)) = self.open_session() else {
            return;
        };
        if !(machine.connected && machine.can_list_skills && machine.can_do(session.agent(), "skills")) {
            return;
        }
        let id = machine.id.clone();
        let Some(detail) = &self.detail else {
            return;
        };
        if detail.skills_request.is_some() || detail.skills_at.is_some_and(|at| at.elapsed() < SKILLS_FRESH) {
            return;
        }
        let request_id = format!("gpui-skills-{}", detail.transcript().session_id);
        let message = ClientToHub::SessionSkills {
            request_id: request_id.clone(),
            machine: id,
            session_id: detail.transcript().session_id.clone(),
        };
        if self.send(&message).is_ok()
            && let Some(detail) = &mut self.detail
        {
            detail.skills_request = Some(request_id);
        }
    }

    /// What a message changes on the open session's screen. Returns `true` when the open transcript changed.
    pub(super) fn message_for_detail(&mut self, message: HubToClient) -> bool {
        // A post's session at its work: its conversation is kept apart from the open one, and its post is drawn again
        // with the screen.
        if self.at_work.takes(&message) {
            self.at_work.take(message);
            return false;
        }
        let page = matches!(message, HubToClient::TranscriptPage { .. });
        let changed = self.message_for_open_detail(message);
        if page {
            // A page shown far back is read on.
            self.load_for_page();
        }
        changed
    }

    /// A new connection: the open transcript may have grown meanwhile, and gasho-hub appends only once asked.
    pub(super) fn snapshot_for_detail(&mut self) {
        trial::reload_subtask(self);
        if self.detail.is_none() {
            return;
        }
        self.load_again();
        self.read_extras(USAGE_MAX_AGE_MS);
    }

    pub(super) fn message_for_open_detail(&mut self, message: HubToClient) -> bool {
        let (changed, message) = self.conversation_message(message);
        let (Some(detail), Some(HubToClient::CommandResult { request_id, result, .. })) =
            (self.detail.as_mut(), message)
        else {
            return changed;
        };
        if detail.skills_request.take_if(|r| *r == request_id).is_some() {
            // A read again that failed keeps the skills read before.
            if result.ok || detail.skills.is_none() {
                detail.skills = Some(result.skills.clone().unwrap_or_default());
            }
            detail.skills_at = result.ok.then(Instant::now);
            detail.skills_error = (!result.ok).then(|| {
                result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("app-skills-not-loaded").into())
            });
        } else if detail.stopping.take_if(|(r, _)| *r == request_id).is_some() {
            detail.stop_said = if result.ok {
                result.warning.clone().map(|warning| (warning.into(), false))
            } else {
                let error = (result.error.clone()).unwrap_or_else(|| i18n::text("app-task-not-stopped").into());
                Some((error.into(), true))
            };
        } else if detail.waking.take_if(|r| *r == request_id).is_some() {
            // In the note of the hibernated session, as gasho-web's HibernationNotice says it.
            let session = self
                .machines
                .session(&detail.transcript().machine, &detail.transcript().session_id);
            if let (false, Some(error), Some((_, session))) = (result.ok, &result.error, session) {
                detail.wake_error = Some(WakeError::new(error.clone(), session));
            }
        } else if detail.cancelling.take_if(|(r, _)| *r == request_id).is_some() {
            detail.said(&result, i18n::text("app-cancel-failed"));
        } else if detail.history.reading.as_deref() == Some(&request_id)
            || detail.history.resuming.as_ref().is_some_and(|(r, _)| *r == request_id)
        {
            if let Some(session_id) = detail.history.result(&request_id, &result) {
                detail.open_next = Some((detail.transcript().machine.clone(), session_id));
            }
        } else if let Some(answer) = detail
            .answers
            .values_mut()
            .find(|a| matches!(a, Answer::Sending { request_id: r, .. } if *r == request_id))
        {
            *answer = if result.ok {
                Answer::Sent { request_id }
            } else {
                Answer::Failed(
                    (result.error.clone())
                        .unwrap_or_else(|| i18n::text("app-not-answered").into())
                        .into(),
                )
            };
        } else if detail.interrupting.take_if(|r| *r == request_id).is_some() {
            detail.said(&result, i18n::text("app-task-not-stopped"));
        }
        false
    }
}
