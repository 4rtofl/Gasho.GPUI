// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Session launcher and permission/question forms on `Root`.

use super::*;

/// Starting sessions.
impl Root {
    /// The launch form open: none while there is none, or while the home's is under a dialog.
    pub(super) fn launcher<'a>(&self, cx: &'a App) -> Option<&'a Launcher> {
        match &self.screen {
            Screen::Connected(live) => live.launcher(cx),
            _ => None,
        }
    }

    /// `change` of the launch form open, which is drawn again.
    pub(super) fn change_launcher<T>(&self, cx: &mut App, change: impl FnOnce(&mut Launcher) -> T) -> Option<T> {
        match &self.screen {
            Screen::Connected(live) => live.change_launcher(cx, change),
            _ => None,
        }
    }

    /// Whether a launch form is open that waits for no answer.
    pub(super) fn launcher_free(&self, cx: &App) -> bool {
        self.launcher(cx).is_some_and(|launcher| !launcher.busy())
    }

    /// Opens the launcher for `machine`, with `folder` picked: one of its list, else typed in (gasho-web's `opened`);
    /// none given, its first folder, or one to type in where it lists none. The home's form, open under a dialog the
    /// launcher opens as, stays under it (gasho-web's are two forms).
    pub(super) fn open_launcher(
        &mut self,
        machine: &str,
        folder: &str,
        placement: LaunchPlacement,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.modal_busy(cx) {
            return;
        }
        let mut launcher = Launcher::new(machine, placement);
        let typed = match live.machines.list.iter().find(|m| m.id == machine) {
            Some(m) if folder.is_empty() => {
                launcher.folder.1 = m.folders.first().cloned();
                String::new()
            }
            Some(m)
                if folder_choices(&m.folders, &[], daemon_at_least(m.daemon_version.as_deref(), 0, 10))
                    .iter()
                    .any(|f| f == folder) =>
            {
                launcher.folder.1 = Some(folder.to_owned());
                String::new()
            }
            _ => folder.to_owned(),
        };
        live.open_launcher(launcher, &typed, cx);
        live.read_account_usage(Some(machine));
        live.drop_dialog(cx);
        if let Some(detail) = &mut live.detail {
            detail.stop_viewing();
        }
        self.menu = None;
        cx.notify();
    }

    /// Picks another machine in the open launcher: its first folder, and the default agent there. What is typed in the
    /// form's fields and the tool open stay (gasho-web's `onChange`).
    pub(super) fn launcher_machine(&mut self, machine: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.launcher(cx).is_none_or(|l| l.busy() || l.machine == machine) {
            return;
        }
        let picked = live.machines.list.iter().find(|m| m.id == machine);
        let folder = picked.and_then(|m| m.folders.first().cloned());
        live.change_launcher(cx, |launcher| {
            *launcher = Launcher {
                folder: (machine.into(), folder),
                tool: launcher.tool,
                made: std::mem::take(&mut launcher.made),
                ..Launcher::new(machine, launcher.placement)
            }
        });
        live.read_account_usage(Some(machine));
        cx.notify();
    }

    /// Closes the launcher, unless something waits for its answer: it stays open to show it.
    pub(super) fn close_launcher(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.close_launcher(cx);
        }
        cx.notify();
    }

    /// A folder typed anew in the launcher: Claude Code's question for the one before goes.
    pub(super) fn folder_typed(&mut self, cx: &mut Context<Self>) {
        if (self.launcher(cx)).is_some_and(|launcher| matches!(launcher.flow, LaunchFlow::NeedsTrust { .. })) {
            self.change_launcher(cx, |launcher| launcher.flow.cancel());
            cx.notify();
        }
        // The tool open shows once a folder is typed: its button has its focus though the window's state is not drawn.
        self.sync_dialog_focus(cx);
    }

    /// 「セッションを開く」 of a session that started with something to tell.
    pub(super) fn open_started(&mut self, cx: &mut Context<Self>) {
        let started = self.change_launcher(cx, |launcher| launcher.started.take()).flatten();
        let Some((machine, session_id, _)) = started else {
            return;
        };
        self.open_session(&machine, &session_id, cx);
    }

    /// Sends what `build` makes of a new `requestId` for the launcher: the `requestId`, once sent.
    pub(super) fn send_for_launcher(
        &mut self,
        build: impl FnOnce(&str, &Machines) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        live.launch_form(cx)?;
        let sent = live.send(&build(&request_id, &live.machines));
        cx.notify();
        live.change_launcher(cx, |launcher| {
            launcher.notice = None;
            launcher.error = sent.as_ref().err().map(|e| e.to_string().into());
        });
        sent.ok().map(|()| request_id)
    }

    /// The working server and the folder to start in, or `None` with the error said when there is no folder (or the
    /// IME is converting).
    pub(super) fn launch_folder(&mut self, cx: &mut Context<Self>) -> Option<(String, String)> {
        if self.composing(&[FOLDER, LAUNCH_NAME], cx) {
            return None;
        }
        let (machine, cwd) = self.launcher_cwd(cx)?;
        if cwd.is_empty() {
            self.change_launcher(cx, |launcher| {
                launcher.error = Some(i18n::text("app-folder-missing").into());
            });
            cx.notify();
            return None;
        }
        Some((machine, cwd))
    }

    pub(super) fn launch(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(launcher) = live.launcher(cx).filter(|l| !l.busy() && l.started.is_none()) else {
            return;
        };
        let Some(machine) = launcher::selected_machine(live, launcher) else {
            return;
        };
        // Claude Code's question on another working server is gone (gasho-web's `trustAsk` of the one shown).
        if matches!(&launcher.flow, LaunchFlow::NeedsTrust { launch, .. } if launch.machine == machine.id) {
            return;
        }
        let agent = launcher.effective_agent(machine, live);
        let account = form_account(machine, agent, launcher.account.as_deref());
        let orchestration = trial::launch_orchestration(live, launcher, machine);
        let agent = Some(agent.to_owned());
        let Some((machine, cwd)) = self.launch_folder(cx) else {
            return;
        };
        let name = Some(self.value(LAUNCH_NAME, cx)).filter(|n| !n.is_empty());
        self.change_launcher(cx, |launcher| launcher.flow.cancel());
        let launch = Launch {
            machine,
            cwd,
            name,
            agent,
            account,
            orchestration,
        };
        let gassho = trial::gassho_mode(self);
        let sent = self.send_for_launcher(
            |request_id, machines| launch.message(request_id, false, machines, gassho),
            cx,
        );
        if let Some(request_id) = sent {
            self.change_launcher(cx, |launcher| launcher.flow.sent(launch, request_id, false));
        }
    }

    /// Launches again what asked whether to trust its folder, trusting it.
    pub(super) fn trust_launch(&mut self, cx: &mut Context<Self>) {
        let Some(launch) = self
            .launcher(cx)
            .filter(|l| !l.busy())
            .and_then(|l| l.flow.to_trust().cloned())
        else {
            return;
        };
        let gassho = trial::gassho_mode(self);
        let sent = self.send_for_launcher(
            |request_id, machines| launch.message(request_id, true, machines, gassho),
            cx,
        );
        if let Some(request_id) = sent {
            self.change_launcher(cx, |launcher| launcher.flow.sent(launch, request_id, true));
        }
    }

    /// 「やめる」 on Claude Code's question: 「起動する」 is back in its place, with the focus it had (gasho-web's
    /// `cancelled`).
    pub(super) fn cancel_trust(&mut self, cx: &mut Context<Self>) {
        self.change_launcher(cx, |launcher| launcher.flow.cancel());
        self.dialog_focus.launch_cancelled = true;
        cx.notify();
    }
}

/// What the header does to the open session, and the answers to questions and plans.
impl Root {
    pub(super) fn detail_mut(&mut self) -> Option<&mut Detail> {
        match &mut self.screen {
            Screen::Connected(live) => live.detail.as_mut(),
            _ => None,
        }
    }

    /// Sends what `build` makes of a new `requestId`, the machine and the open session: the `requestId`, once sent.
    pub(super) fn send_for_session(
        &mut self,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        self.send_to_session(None, build, cx)
    }

    /// [`Self::send_for_session`] for the session `to` (its working server and id), or the open one; what went wrong is
    /// said on the open session's screen.
    pub(super) fn send_to_session(
        &mut self,
        to: Option<(String, String)>,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let transcript = live.detail.as_ref()?.transcript();
        let (machine, session_id) = to.unwrap_or_else(|| (transcript.machine.clone(), transcript.session_id.clone()));
        let message = build(request_id.clone(), machine, session_id);
        let sent = live.send(&message);
        let detail = live.detail.as_mut()?;
        detail.notice = None;
        cx.notify();
        match sent {
            Ok(()) => {
                detail.error = None;
                Some(request_id)
            }
            Err(e) => {
                detail.error = Some(e.to_string().into());
                None
            }
        }
    }

    /// In the message box of the conversation on the screen, `prompt_focused` when it has the focus: not behind a panel
    /// that took the conversation's place, which keeps the focus the message box had.
    pub(super) fn in_prompt(&self, prompt_focused: bool) -> bool {
        prompt_focused && !self.panel_alone()
    }

    pub(super) fn interrupt(&mut self, cx: &mut Context<Self>) {
        if self.detail_mut().is_none_or(|d| d.interrupting.is_some()) {
            return;
        }
        let sent = self.send_for_session(
            |request_id, machine, session_id| ClientToHub::SessionInterrupt {
                request_id,
                machine,
                session_id,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.interrupting = Some(request_id);
        }
    }

    /// Takes back an input waiting on the working server (the pages' list of what was sent).
    pub(super) fn cancel_input(&mut self, input_id: &str, cx: &mut Context<Self>) {
        if self.detail_mut().is_none_or(|d| d.cancelling.is_some()) {
            return;
        }
        let input = input_id.to_owned();
        let sent = self.send_for_session(
            |request_id, machine, session_id| ClientToHub::SessionCancelInput {
                request_id,
                machine,
                session_id,
                input_id: input,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.cancelling = Some((request_id, input_id.to_owned()));
        }
    }

    /// Ctrl+Alt+W and the palette's 「セッションを削除」: the dialog asks whether to remove the open session.
    pub(super) fn ask_remove_open(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.removable_session_machine().is_none() {
            return;
        }
        let Some((machine, session)) = live.open_session().map(|(m, s)| (m.id.clone(), s.session_id.clone())) else {
            return;
        };
        self.drop_palette(cx);
        self.popover = None;
        self.ask_remove(&machine, &session, cx);
    }

    /// Keeps a form for each permission request of the open session that asks questions or a plan, and none for
    /// those gone.
    pub(super) fn sync_forms(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let screens = gasho_gpui::trial::SENJU;
        let requests: Vec<_> = match live.open_session() {
            Some((_, session)) => session
                .permission_requests
                .iter()
                .filter(|r| {
                    matches!(
                        permission_card(r, screens),
                        PermissionCard::Questions(_)
                            | PermissionCard::Plan(_)
                            | PermissionCard::Screen(_)
                            | PermissionCard::Browser(_)
                    )
                })
                .cloned()
                .collect(),
            None => vec![],
        };
        let speaker = agent_speaker(live.open_session().map_or(CLAUDE, |(_, session)| session.agent())).to_owned();
        let at = trial::Conversation::now();
        let Some(detail) = &mut live.detail else {
            return;
        };
        detail
            .forms
            .retain(|f| requests.iter().any(|r| r.id == f.permission_id));
        for request in requests {
            if detail.forms.iter().any(|f| f.permission_id == request.id) {
                continue;
            }
            let form = match permission_card(&request, screens) {
                PermissionCard::Questions(questions) => {
                    let fields: Vec<_> = (0..questions.len())
                        .map(|q| {
                            let field = cx.new(|cx| {
                                TextInput::new(true, "", Placeholder::Text("app-other-answer"), cx)
                                    .question()
                                    .tab_stop()
                            });
                            let permission = request.id.clone();
                            cx.subscribe(&field, move |this, field, event, cx| {
                                at.on(this, |this| match event {
                                    InputEvent::Submit => this.answer_questions(&permission, cx),
                                    InputEvent::Edited => {
                                        let text = field.read(cx).text().to_owned();
                                        this.write_answer(&permission, q, &text, cx);
                                    }
                                    _ => {}
                                });
                            })
                            .detach();
                            cx.observe(&field, |_, _, cx| cx.notify()).detach();
                            field
                        })
                        .collect();
                    let question = QuestionControls {
                        options: questions
                            .iter()
                            .map(|q| q.options.iter().map(|_| ScrollFocus::stop(cx)).collect())
                            .collect(),
                        others: questions.iter().map(|_| ScrollFocus::stop(cx)).collect(),
                        text: fields
                            .iter()
                            .map(|field| ScrollFocus::new(field.read(cx).focus_handle(cx)))
                            .collect(),
                        stop: ScrollFocus::stop(cx),
                        answer: ScrollFocus::stop(cx),
                        scroll: ScrollHandle::new(),
                    };
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::new(questions),
                        fields,
                        question: Some(question),
                        revise: None,
                    }
                }
                PermissionCard::Plan(_) => {
                    // Enter breaks the line, and Ctrl+Enter (⌘+Enter) sends it back (gasho-web's `sendOnModEnter`).
                    let field = cx.new(|cx| {
                        TextInput::new(true, "", Placeholder::Text("app-plan-feedback"), cx)
                            .send_with_modifier()
                            .pass_tab()
                    });
                    let permission = request.id.clone();
                    cx.subscribe(&field, move |this, _, event, cx| {
                        if matches!(event, InputEvent::Submit) {
                            at.on(this, |this| this.send_back_plan(&permission, cx));
                        }
                    })
                    .detach();
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::default(),
                        fields: vec![field],
                        question: None,
                        revise: Some(detail.revise_stop(&request.id, cx).focus),
                    }
                }
                PermissionCard::Screen(_) | PermissionCard::Browser(_) => {
                    // 断る opens it; Ctrl+Enter (⌘+Enter) refuses with what was written, as 断る does.
                    let placeholder = i18n::text_with("app-screen-feedback", [("agent", speaker.as_str().into())]);
                    let field = cx.new(|cx| {
                        TextInput::new(true, "", placeholder, cx)
                            .send_with_modifier()
                            .pass_tab()
                    });
                    let permission = request.id.clone();
                    cx.subscribe(&field, move |this, _, event, cx| {
                        if matches!(event, InputEvent::Submit) {
                            at.on(this, |this| this.send_back_plan(&permission, cx));
                        }
                    })
                    .detach();
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::default(),
                        fields: vec![field],
                        question: None,
                        revise: Some(detail.revise_stop(&request.id, cx).focus),
                    }
                }
                PermissionCard::Terminal(_) | PermissionCard::Permission => continue,
            };
            detail.forms.push(form);
        }
    }

    pub(super) fn form(&self, permission_id: &str) -> Option<&PermissionForm> {
        match &self.screen {
            Screen::Connected(live) => live
                .detail
                .as_ref()?
                .forms
                .iter()
                .find(|f| f.permission_id == permission_id),
            _ => None,
        }
    }

    /// Whether the IME is converting in one of the form's fields.
    pub(super) fn form_composing(&self, permission_id: &str, cx: &App) -> bool {
        self.form(permission_id)
            .is_some_and(|f| f.fields.iter().any(|field| field.read(cx).is_composing()))
    }

    pub(super) fn draft_mut(&mut self, permission_id: &str) -> Option<&mut QuestionDraft> {
        let forms = &mut self.detail_mut()?.forms;
        Some(&mut forms.iter_mut().find(|f| f.permission_id == permission_id)?.draft)
    }

    /// Chooses a question's choice `at` ([`QuestionDraft::choose`]).
    pub(super) fn toggle_option(&mut self, permission_id: &str, question: usize, at: usize, cx: &mut Context<Self>) {
        if let Some(draft) = self.draft_mut(permission_id) {
            draft.choose(question, at);
        }
        cx.notify();
    }

    /// What is written as a question's answer: something written chooses it.
    pub(super) fn write_answer(&mut self, permission_id: &str, question: usize, text: &str, cx: &mut Context<Self>) {
        if let Some(draft) = self.draft_mut(permission_id) {
            draft.set_text(question, text);
        }
        cx.notify();
    }

    pub(super) fn question_option_key(
        &mut self,
        permission_id: &str,
        (question, option, multi): (usize, usize, bool),
        event: &KeyDownEvent,
        focus_option: impl FnOnce(&ScrollFocus, &ScrollHandle, &ScrollHandle, &mut App),
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        // `<fieldset disabled>`: while the answer is sent, once it was taken, and while the working server is offline.
        let connected = matches!(&self.screen, Screen::Connected(live)
            if live.open_session().is_some_and(|(machine, _)| machine.connected));
        let Some(detail) = self.detail_ref().filter(|d| connected && !d.answer_held(permission_id)) else {
            return;
        };
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let Some(controls) = &form.question else {
            return;
        };
        // The options, then the tile of the answer written: a radio group's arrows go round them all.
        let choices = controls.options[question].len() + 1;
        let selected = match reading::along(&event.keystroke.key) {
            // The card over the pages' message box: Enter answers, as its button does.
            "enter" if !event.is_held && self.card_keyed(permission_id) => {
                self.answer_questions(permission_id, cx);
                cx.stop_propagation();
                return;
            }
            "space" if !event.is_held => option,
            "left" | "up" if !multi => (option + choices - 1) % choices,
            "right" | "down" if !multi => (option + 1) % choices,
            _ => return,
        };
        if selected != option {
            focus_option(
                controls.choice(question, selected),
                &controls.scroll,
                &detail.permission_scroll,
                cx,
            );
        }
        self.toggle_option(permission_id, question, selected, cx);
        cx.stop_propagation();
    }

    pub(super) fn question_answer_key(&mut self, permission_id: &str, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if !event.is_held
            && !event.keystroke.modifiers.modified()
            && matches!(event.keystroke.key.as_str(), "space" | "enter")
        {
            self.answer_questions(permission_id, cx);
            cx.stop_propagation();
        }
    }

    pub(super) fn answer_questions(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let Some(answers) = form.draft.answers() else {
            return;
        };
        self.answer_with(permission_id, PermissionDecision::Allow, Some(answers), None, None, cx);
    }

    pub(super) fn approve_plan(&mut self, permission_id: &str, mode: PlanMode, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        self.answer_with(permission_id, PermissionDecision::Allow, None, Some(mode), None, cx);
    }

    /// Opens the field of what to change in the plan `permission_id`, which takes the focus (gasho-web's `autoFocus`).
    pub(super) fn open_revise(&mut self, permission_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_revising(permission_id, true, cx);
        if let Some(field) = self.form(permission_id).and_then(|f| f.fields.first()).cloned() {
            window.focus(&field.read(cx).focus_handle(cx), cx);
        }
    }

    /// Closes it: the button that opened it has the focus back, the field and 戻る that had it being gone.
    pub(super) fn close_revise(&mut self, permission_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_revising(permission_id, false, cx);
        if let Some(button) = self.form(permission_id).and_then(|f| f.revise.clone()) {
            window.focus(&button, cx);
        }
    }

    pub(super) fn set_revising(&mut self, permission_id: &str, on: bool, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let key = format!("revise-{permission_id}");
            let toggled = detail.toggled.make_mut();
            if on {
                toggled.insert(key);
            } else {
                toggled.remove(&key);
            }
        }
        cx.notify();
    }

    /// Sends the plan back with what was written, or declines it when nothing was; refuses a question of a screen tool
    /// or about a site with what was written for the agent, or without it.
    pub(super) fn send_back_plan(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let message = form
            .fields
            .first()
            .map(|f| f.read(cx).text().trim().to_owned())
            .filter(|m| !m.is_empty());
        self.answer_with(permission_id, PermissionDecision::Deny, None, None, message, cx);
    }
}
