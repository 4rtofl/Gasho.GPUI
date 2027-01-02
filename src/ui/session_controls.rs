// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Session tabs, header, history, viewer, and composer helper actions on `Root`.

use super::*;

/// The session screen's tabs, header, message box, footer and image viewer.
impl Root {
    pub(super) fn detail_ref(&self) -> Option<&Detail> {
        match &self.screen {
            Screen::Connected(live) => live.detail.as_ref(),
            _ => None,
        }
    }

    /// The conversations on the screen: the open session's, then the one in the panel beside it.
    pub(super) fn details(&self) -> impl Iterator<Item = &Detail> {
        let live = match &self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        };
        live.into_iter()
            .flat_map(|live| live.detail.iter().chain(trial::beside(&live.subtasks)))
    }

    /// A window of a computer's width, high enough for the header and the conversation (gasho-web's `ROOMY`).
    pub(super) fn roomy(&self) -> bool {
        !self.sidebar.narrow && self.sidebar.window_height >= ROOMY_HEIGHT
    }

    pub(super) fn header_open(&self) -> bool {
        if trial::header_stays(self) {
            true
        } else if self.roomy() {
            self.header.roomy
        } else {
            self.header.small
        }
    }

    pub(super) fn toggle_header(&mut self, cx: &mut Context<Self>) {
        if self.roomy() {
            self.header.roomy = !self.header.roomy;
            let hidden = !self.header.roomy;
            // As gasho-web's, where the choice cannot be kept: for as long as the app runs, saying nothing.
            let _ = self.save_config(|saved| saved.session_header_hidden = hidden);
        } else {
            self.header.small = !self.header.small;
        }
        cx.notify();
    }

    /// Opens a popover, or closes it when it is open (or was just closed by the press on its own button).
    pub(super) fn toggle_popover(&mut self, popover: Popover, cx: &mut Context<Self>) {
        let just_closed = self
            .dismissed
            .take()
            .is_some_and(|(p, at)| p == popover && at.elapsed() < Duration::from_millis(300));
        if self.popover == Some(popover) || just_closed {
            self.popover = None;
        } else {
            self.popover = Some(popover);
            match popover {
                Popover::History => self.read_tab_history(cx),
                Popover::Usage => {
                    if let Screen::Connected(live) = &mut self.screen {
                        live.read_extras(USAGE_DETAILS_MAX_AGE_MS);
                    }
                }
                Popover::Context
                | Popover::Memory
                | Popover::Model
                | Popover::Effort
                | Popover::Tools
                | Popover::EffortSlider
                | Popover::SentPrompts
                | Popover::Repos
                | Popover::Plus => {}
                #[cfg(feature = "canary")]
                Popover::PanelGroup | Popover::HeaderMore => {}
            }
        }
        cx.notify();
    }

    /// A press outside the open popover closes it.
    pub(super) fn dismiss_popover(&mut self, cx: &mut Context<Self>) {
        if let Some(popover) = self.popover.take() {
            self.dismissed = Some((popover, Instant::now()));
            cx.notify();
        }
    }

    pub(super) fn close_popover(&mut self, cx: &mut Context<Self>) {
        self.popover = None;
        cx.notify();
    }

    /// Asks gasho-hub to read the plan usage again now.
    pub(super) fn reread_usage(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.read_extras(0);
        }
        cx.notify();
    }

    /// The open session's machine and the top folder of its worktree.
    pub(super) fn open_worktree_folder(&self) -> Option<(String, String)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if let Route::Worktree { machine, path } | Route::PluginTab { machine, path, .. } = &live.route {
            return Some((machine.clone(), path.clone()));
        }
        let (machine, session) = live.open_session()?;
        let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
        Some((machine.id.clone(), path.clone()))
    }

    /// Reads the past conversations of the open session's worktree, as the list opens: what a resume warned of before
    /// is no longer told.
    pub(super) fn read_tab_history(&mut self, cx: &mut Context<Self>) {
        let Some((machine, cwd)) = self.open_worktree_folder() else {
            return;
        };
        let mut subfolders = false;
        if let Screen::Connected(live) = &mut self.screen {
            // A git worktree's sessions may run in the folders inside it: theirs are listed too (gasho-web's
            // `worktree.subfolders`).
            let key = worktree::key(&machine, &cwd);
            subfolders = live.machines.list.worktrees().iter().any(|e| e.key == key && e.git);
            let history = live
                .detail
                .as_mut()
                .map_or(&mut live.worktree_history, |d| &mut d.history);
            history.notice = None;
        }
        self.send_tab_history(
            |request_id| ClientToHub::SessionHistory {
                request_id,
                machine,
                cwd,
                subfolders: subfolders.then_some(true),
            },
            None,
            cx,
        );
    }

    /// Opens the past conversation `session_id` again: with the account picked above the list for its agent, while the
    /// working server still offers it, else the one it ran with (gasho-web's `resume` of `SessionHistory`).
    pub(super) fn resume_from_tabs(&mut self, session_id: &str, cx: &mut Context<Self>) {
        let Some((machine, _)) = self.open_worktree_folder() else {
            return;
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let history = live.detail.as_ref().map_or(&live.worktree_history, |d| &d.history);
        let agent = (history.list.iter().flatten())
            .find(|c| c.session_id == session_id)
            .map_or(CLAUDE, |c| agent_of(c.agent.as_deref()));
        let account = live
            .machines
            .list
            .iter()
            .find(|m| m.id == machine)
            .and_then(|m| launch_account(m, agent, history.accounts.get(agent).map(String::as_str)));
        let resumed = session_id.to_owned();
        let session_id = session_id.to_owned();
        self.send_tab_history(
            |request_id| ClientToHub::SessionResume {
                request_id,
                machine,
                session_id,
                account,
            },
            Some(resumed),
            cx,
        );
    }

    /// Picks `account` above the past conversations for `agent`'s; none: the one each ran with.
    pub(super) fn pick_history_account(&mut self, agent: &str, account: Option<String>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        if history.resuming.is_some() {
            return;
        }
        match account {
            Some(account) => history.accounts.insert(agent.to_owned(), account),
            None => history.accounts.remove(agent),
        };
        cx.notify();
    }

    /// 「開く」 under what the resume warned of: goes to the session it opened.
    pub(super) fn open_history_notice(&mut self, cx: &mut Context<Self>) {
        let Some((machine, _)) = self.open_worktree_folder() else {
            return;
        };
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        let Some((session_id, _)) = history.notice.take() else {
            return;
        };
        self.popover = None;
        self.open_session(&machine, &session_id, cx);
    }

    /// Sends what `message` makes, to read the worktree's past conversations, or to resume one (`resuming`).
    pub(super) fn send_tab_history(
        &mut self,
        message: impl FnOnce(String) -> ClientToHub,
        resuming: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live.detail.as_ref().map_or(&live.worktree_history, |d| &d.history);
        if history.reading.is_some() || history.resuming.is_some() {
            return;
        }
        let sent = live.send(&message(id.clone()));
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        history.error = None;
        match (sent, resuming) {
            (Ok(()), Some(session_id)) => history.resuming = Some((id, session_id)),
            (Ok(()), None) => history.reading = Some(id),
            (Err(e), _) => history.error = Some(e.to_string().into()),
        }
        cx.notify();
    }

    pub(super) fn worktree_history_result(&mut self, id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Route::Worktree { machine, .. } | Route::PluginTab { machine, .. } = &live.route
            && let Some(session) = live.worktree_history.result(id, result)
        {
            let machine = machine.clone();
            self.open_session(&machine, &session, cx);
        }
    }

    /// Starts a session in the open session's worktree at once, as the tabs' "+" does.
    pub(super) fn launch_in_worktree(&mut self, cx: &mut Context<Self>) {
        self.launch_in_worktree_as(None, None, cx);
    }

    /// The tabs' "+": starts a session in the open worktree, with the agent and account picked from its menu, or the
    /// default ones.
    pub(super) fn launch_in_worktree_as(
        &mut self,
        agent: Option<&'static str>,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some((machine, cwd)) = self.open_worktree_folder() else {
            return;
        };
        let request_id = self.request_id();
        let gassho = super::trial::gassho_mode(self);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.tab_launching() {
            return;
        }
        // The agent picked from the menu, else the default one where this working server can start it (gasho-web's
        // `launchAgentFor`): gasho-hub does not apply the default itself.
        let (agent, account) = match live.machines.list.iter().find(|m| m.id == machine) {
            Some(m) => {
                let default = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
                let agent = launch_agent(m, agent, default);
                (Some(agent.to_owned()), launch_account(m, agent, account.as_deref()))
            }
            None => (None, None),
        };
        live.tab_launch_error = None;
        let key = worktree::key(&machine, &cwd);
        let title = (live.machines.list.worktrees().iter())
            .find(|e| e.key == key)
            .map_or_else(|| worktree::basename(&cwd).to_owned(), |e| e.title().to_owned());
        let launch = Launch {
            machine,
            cwd,
            name: None,
            agent,
            account,
            orchestration: None,
        };
        match live.send(&launch.message(&request_id, false, &live.machines, gassho)) {
            Ok(()) => {
                live.tab_launch = Some(TabLaunch {
                    request_id,
                    launch,
                    page: live.route.clone(),
                    title,
                    handed: false,
                })
            }
            Err(e) => live.tab_launch_error = Some(e.to_string().into()),
        }
        cx.notify();
    }

    /// Stops a background task of the session `to` (a post's at its work), or of the open session; or all of them. The
    /// stop on its way and what it said are the open session's screen's, where it was pressed.
    pub(super) fn stop_task(&mut self, to: Option<(String, String)>, task_id: Option<String>, cx: &mut Context<Self>) {
        if self.detail_ref().is_none_or(|d| d.stopping.is_some()) {
            return;
        }
        let task = task_id.clone();
        let sent = self.send_to_session(
            to,
            |request_id, machine, session_id| ClientToHub::SessionStopTask {
                request_id,
                machine,
                session_id,
                task_id: task,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.stopping = Some((request_id, task_id));
            detail.stop_said = None;
        }
    }

    /// What the last stop said is of the work in the background then: once none runs, in the open session nor in those
    /// the posts shown are at work in, it is no longer said.
    pub(super) fn forget_stop_said(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let at_work = live.posts_at_work();
        let idle = live
            .open_session()
            .is_none_or(|(_, session)| session.background.is_empty())
            && at_work.iter().all(|(machine, id)| {
                (live.machines.list.iter())
                    .filter(|m| m.id == *machine)
                    .flat_map(|m| &m.sessions)
                    .all(|s| s.session_id != *id || s.background.is_empty())
            });
        if let Some(detail) = live.detail.as_mut().filter(|_| idle) {
            detail.stop_said = None;
        }
    }

    pub(super) fn toggle_background(&mut self, cx: &mut Context<Self>) {
        self.background_open = !self.background_open;
        let open = self.background_open;
        if let Some(detail) = self.detail_mut() {
            detail.background_open = open;
        }
        if let Err(e) = self.save_config(|saved| saved.background_hidden = !open) {
            self.notice = Some(i18n::text_with("app-background-not-kept", [("error", e.into())]).into());
        }
        cx.notify();
    }

    /// Brings back a hibernated session that could not be. Why it could not be sent, or why it failed, is said in the
    /// session's note in place of what it says, until it is asked again (gasho-web's HibernationNotice).
    pub(super) fn wake(&mut self, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (Some((_, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return;
        };
        if detail.waking.is_some() {
            return;
        }
        let message = ClientToHub::SessionWake {
            request_id: request_id.clone(),
            machine: detail.transcript().machine.clone(),
            session_id: detail.transcript().session_id.clone(),
        };
        let sent = live.send(&message).map_err(|e| WakeError::new(e.to_string(), session));
        let Some(detail) = &mut live.detail else {
            return;
        };
        match sent {
            Ok(()) => {
                detail.waking = Some(request_id);
                detail.wake_error = None;
            }
            Err(error) => detail.wake_error = Some(error),
        }
        cx.notify();
    }

    /// Keeps `pick` for the next message, and `close`s the popover it was picked in.
    pub(super) fn pick(&mut self, pick: pickers::Pick, close: bool, cx: &mut Context<Self>) {
        if let pickers::Pick::More(more) = pick {
            // The list stays open, the keys on the model picked among the others, else on the first of them, or back
            // on 「その他のモデル」 (gasho-web's `openMore` and `back`).
            if let Some(detail) = self.detail_mut() {
                detail.models_more = more;
            }
            let row = self.box_pickers().and_then(|p| {
                let to = if more { &*p.model } else { pickers::MORE };
                p.models.iter().position(|m| m.id == to)
            });
            self.light_list_row(Some(row.unwrap_or(usize::from(more))), cx);
            return;
        }
        if let Some(detail) = self.detail_mut() {
            pick.keep(&mut detail.picks);
        }
        if close {
            self.popover = None;
        }
        cx.notify();
    }

    /// Opens the effort level's slider, or closes it.
    pub(super) fn toggle_effort_slider(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::EffortSlider, cx);
        if self.popover == Some(Popover::EffortSlider) {
            // As Radix gives its slider the focus: the keys move it, not the cursor of the message box.
            window.focus(&self.focus, cx);
        }
    }

    /// The keys of the open slider of the effort level, as Radix's slider takes them: whether `key` was one.
    pub(super) fn effort_slider_key(&mut self, key: &str, shift: bool, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return false;
        };
        let catalog = pickers::catalog_of(machine, session);
        let Some(pickers) = pickers::pickers(machine, session, &detail.picks, now_ms(), catalog) else {
            return false;
        };
        let Some(slider) = &pickers.efforts else {
            return false;
        };
        let Some(to) = slider.step(key, shift) else {
            return false;
        };
        if let Some(level) = slider.moved(to) {
            let pick = pickers.pick_effort(level.id.clone());
            self.pick(pick, false, cx);
        }
        true
    }

    /// Turns `tool` on or off for the next message, from what is picked or what the session uses `now`.
    pub(super) fn toggle_prompt_tool(&mut self, tool: pickers::Tool, now: bool, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let pick = match tool {
                pickers::Tool::Ultracode => &mut detail.picks.ultracode,
                pickers::Tool::Fast => &mut detail.picks.fast,
                pickers::Tool::Plan => &mut detail.picks.plan,
                pickers::Tool::Goal => &mut detail.picks.goal,
                pickers::Tool::Orchestration => &mut detail.picks.orchestration,
                pickers::Tool::Simplify => &mut detail.picks.simplify,
            };
            *pick = Some(!pick.unwrap_or(now));
        }
        cx.notify();
    }

    /// Copies a code block's `code`, and has its button say so for `hold`.
    pub(super) fn copy_code(&mut self, key: &str, code: &str, hold: Duration, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.to_owned()));
        let timer = cx.background_executor().timer(hold);
        let at = trial::Conversation::now();
        let until = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                at.on(this, |this| {
                    if let Some(detail) = this.detail_mut() {
                        detail.copied = None;
                    }
                    this.conversation_shows(cx);
                });
            })
            .ok();
        });
        if let Some(detail) = self.detail_mut() {
            detail.copied = Some(key.to_owned());
            detail.copied_until = Some(until);
        }
        self.conversation_shows(cx);
    }

    pub(super) fn open_viewer(&mut self, paths: Vec<String>, index: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.viewer = Some(Viewer {
                paths,
                index,
                actual: false,
                stage: None,
                playback: Default::default(),
            });
        }
        self.read_viewed_image(cx);
        cx.notify();
    }

    pub(super) fn step_viewer(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut()) {
            let len = viewer.paths.len() as isize;
            let index = (viewer.index as isize + by).rem_euclid(len.max(1)) as usize;
            if index != viewer.index {
                // The keys are not for the image it was at, while the next one is read.
                viewer.playback = Default::default();
            }
            viewer.index = index;
            viewer.actual = false;
        }
        self.read_viewed_image(cx);
        cx.notify();
    }

    /// Reads the image the viewer shows, when it is not read yet: one Claude offered as a file is read only once opened.
    pub(super) fn read_viewed_image(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let online = detail::Files::of(live).online;
        let Some(path) = live
            .detail
            .as_ref()
            .and_then(|d| d.viewer.as_ref().and_then(|v| v.paths.get(v.index).cloned()))
        else {
            return;
        };
        if online {
            self.read_shown_image(&path, cx);
        }
    }

    /// Shows the viewer's image at its own size, or fit to the window again.
    pub(super) fn toggle_viewer_size(&mut self, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut()) {
            viewer.actual = !viewer.actual;
        }
        cx.notify();
    }

    pub(super) fn measure_viewer_stage(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut())
            && viewer.stage != Some(bounds)
        {
            viewer.stage = Some(bounds);
            cx.notify();
        }
    }

    /// Whether an image or a file is open over the whole window, and drawn: a dialog or the settings show in its place.
    pub(super) fn viewer_shown(&self, cx: &App) -> bool {
        !self.modal_open(cx) && self.detail_ref().is_some_and(|detail| detail.viewing())
    }

    /// Closes the image or the file seen over the window: one opened from another file there goes back to that file.
    pub(super) fn close_viewed(&mut self, cx: &mut Context<Self>) {
        if self.detail_mut().is_some_and(trial::close_inner_file) {
            cx.notify();
        } else {
            self.close_viewer(cx);
        }
    }

    pub(super) fn close_viewer(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.stop_viewing();
        }
        cx.notify();
    }

    pub(super) fn scroll_to_latest(&mut self, cx: &mut Context<Self>) {
        let reduced = anim::motion_reduced(cx);
        if let Some(detail) = self.detail_mut() {
            detail.glide_to_end(cx.background_executor().now(), reduced);
        }
        cx.notify();
    }

    /// The message box over the end of the conversation is now `height` tall, its working server `online` or not: the
    /// conversation stays at its end if it was there, but where it is read as the working server goes or comes back.
    pub(super) fn composer_resized(&mut self, height: Pixels, online: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        // Told for the first time, as the conversation opened is first shown whole, its working server neither went nor came
        // back.
        let first = detail.composer_height == px(0.);
        let turned = std::mem::replace(&mut detail.composer_online, online) != online && !first;
        if detail.composer_height != height {
            if !turned && detail.near_end() {
                detail.scroll_to_bottom();
            }
            detail.composer_height = height;
            self.conversation_changed(cx);
            // The Chat page draws the conversation itself.
            if self.chat_stops(cx).is_some() {
                self.composer_shows(cx);
            }
        }
    }

    /// Opens the list of the messages sent from its pill, or closes it.
    pub(super) fn toggle_sent_prompts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::SentPrompts, cx);
        let open = self.popover == Some(Popover::SentPrompts);
        if let Some(detail) = self.detail_mut() {
            detail.sent_highlight = None;
            detail.sent_center.set(open);
        }
        if open {
            // As Radix gives its menu the focus: the keys go to the list, not to the message box.
            window.focus(&self.focus, cx);
        }
    }

    /// Opens it as a key pressed on the pill does, its first item highlighted, as Radix's menu: the pill keeps the focus,
    /// and the keys go on from it to the list ([`Self::sent_prompts_key`]).
    pub(super) fn open_sent_prompts_by_key(&mut self, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::SentPrompts, cx);
        if let Some(detail) = self.detail_mut() {
            detail.sent_highlight = Some(0);
            detail.sent_center.set(true);
        }
    }

    pub(super) fn highlight_sent(&mut self, item: Option<usize>, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.sent_highlight != item
        {
            detail.sent_highlight = item;
            cx.notify();
        }
    }

    /// The pointer left `item` of the list of the messages sent: it is highlighted no more, unless the keys moved on.
    pub(super) fn unhighlight_sent(&mut self, item: usize, cx: &mut Context<Self>) {
        if self
            .detail_ref()
            .is_some_and(|detail| detail.sent_highlight == Some(item))
        {
            self.highlight_sent(None, cx);
        }
    }

    /// Scrolls the transcript to the message sent at its `row`, and closes the list of them.
    pub(super) fn pick_sent_prompt(&mut self, row: usize, cx: &mut Context<Self>) {
        let reduced = anim::motion_reduced(cx);
        let covered = px(trial::header_over_conversation(self));
        if let Some(detail) = self.detail_mut() {
            detail.scroll_to_sent(row, covered, cx.background_executor().now(), reduced);
        }
        self.close_popover(cx);
    }

    /// The keys of the open list of the messages sent, as Radix's menu takes them: whether `key` was one.
    pub(super) fn sent_prompts_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(detail) = self.detail_mut() else {
            return false;
        };
        if matches!(key, "enter" | "space") {
            let Some(row) = detail::highlighted_sent_row(detail) else {
                return false;
            };
            self.pick_sent_prompt(row, cx);
        } else if detail::step_sent_highlight(detail, key) {
            cx.notify();
        } else {
            return false;
        }
        true
    }

    /// Puts `emoji` in place of the ":" and name before the message box's cursor.
    pub(super) fn pick_emoji(&mut self, emoji: &str, cx: &mut Context<Self>) {
        let input = self.message_box(cx).read(cx);
        let at = input.selected_range();
        let Some((text, cursor)) = at
            .is_empty()
            .then(|| emoji::complete(input.text(), at.start, emoji))
            .flatten()
        else {
            return;
        };
        self.history_edited(cx);
        // As typed: Ctrl+Z takes the emoji back to its name (gasho-web's `putEmoji`).
        self.message_box(cx)
            .update(cx, |input, cx| input.edit_text_at(&text, cursor, cx));
        self.composer_shows(cx);
    }

    pub(super) fn pick_skill(&mut self, skill: &SkillInfo, cx: &mut Context<Self>) {
        self.history_edited(cx);
        self.box_rewritten(cx);
        self.set_value(INPUT, &slash::complete(skill), cx);
        self.composer_shows(cx);
    }

    pub(super) fn history_edited(&self, cx: &mut App) {
        if let Some(key) = self
            .detail_ref()
            .map(|d| (d.transcript().machine.clone(), d.transcript().session_id.clone()))
        {
            self.update_composer(cx, |composer| {
                if let Some(history) = composer.prompt_histories.get_mut(&key) {
                    history.on_edit();
                }
            });
        }
    }

    pub(super) fn recall_history(&mut self, nav: HistoryNav, cx: &mut Context<Self>) {
        let Some(key) = self
            .detail_ref()
            .map(|d| (d.transcript().machine.clone(), d.transcript().session_id.clone()))
        else {
            return;
        };
        let current = self.message_box(cx).read(cx).text().to_owned();
        let next = self.update_composer(cx, |composer| {
            let history = composer.prompt_histories.get_mut(&key)?;
            match nav {
                HistoryNav::Up => history.recall_up(&current).map(|s| (s.to_owned(), 0usize)),
                HistoryNav::Down => history.recall_down().map(|s| (s.to_owned(), s.len())),
            }
        });
        if let Some((text, cursor)) = next {
            self.message_box(cx)
                .update(cx, |input, cx| input.set_text_at(&text, cursor, cx));
            self.box_rewritten(cx);
        }
    }

    pub(super) fn outside_banner_for(
        &self,
        live: &Live,
        machine_id: &str,
        worktree_path: &str,
    ) -> Option<OutsideBanner> {
        let worktree_key = worktree::key(machine_id, worktree_path);
        let notice = self.outside_notices.get(&worktree_key).cloned();
        let machine = live.machines.list.iter().find(|m| m.id == machine_id)?;
        let outside_ids: Vec<String> = outside::outside_sessions(machine, worktree_path)
            .into_iter()
            .map(|s| s.session_id.clone())
            .collect();
        let visible = self.outside_dismissed.is_visible(&worktree_key, &outside_ids);
        if !visible && notice.is_none() {
            return None;
        }
        Some(OutsideBanner {
            machine_id: machine_id.to_owned(),
            worktree_path: worktree_path.to_owned(),
            worktree_key,
            outside_ids,
            usable: machine.connected && machine.can_end,
            notice,
        })
    }

    /// Closes the banner of the worktree `worktree_key` over the conversations open outside Gasho now, and keeps that
    /// for the next run. Not kept, it stays closed for this run only, as gasho-web's blocked localStorage does.
    pub(super) fn dismiss_outside(&mut self, worktree_key: &str, outside_ids: Vec<String>, cx: &mut Context<Self>) {
        self.outside_dismissed.dismiss(worktree_key, outside_ids);
        let dismissed = self.outside_dismissed.clone();
        if let Err(e) = self.save_config(|saved| saved.outside_dismissed = dismissed) {
            eprintln!("Gasho の外の会話の帯を閉じたことを保存できませんでした: {e}");
        }
        cx.notify();
    }

    pub(super) fn clear_outside_notice(&mut self, worktree_key: &str, cx: &mut Context<Self>) {
        self.outside_notices.remove(worktree_key);
        cx.notify();
    }
}
