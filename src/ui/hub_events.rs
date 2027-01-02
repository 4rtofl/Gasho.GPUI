// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Hub WebSocket event handling for `Root`.

use super::*;

/// What the events taken at once leave to do, once, after them ([`Root::ws_events`]).
#[derive(Default)]
pub(super) struct AfterEvents {
    /// An event besides those of the panels and the terminal was taken.
    pub(super) any: bool,
    pub(super) restore: bool,
    pub(super) sync_notification_reads: bool,
    pub(super) machines_changed: bool,
    /// The plugins changed: the settings' fields of theirs are made again for them.
    pub(super) plugins_changed: bool,
    /// What the open session's images depended on as the messages taken since an event of another kind began: `None`
    /// once they are seen to.
    pub(super) media_was: Option<MediaState>,
    /// Those messages brought entries, or images sent again.
    pub(super) media: bool,
}

/// What decides which images of the open session are read ([`Root::fetch_media`]), besides its entries.
#[derive(Default, PartialEq)]
pub(super) struct MediaState {
    session: Option<(String, String)>,
    pub(super) online: bool,
    thumbnails: bool,
}

impl MediaState {
    pub(super) fn of(live: &Live) -> Self {
        let files = detail::Files::of(live);
        Self {
            session: live
                .detail
                .as_ref()
                .map(|d| (d.transcript().machine.clone(), d.transcript().session_id.clone())),
            online: files.online,
            thumbnails: files.thumbnails,
        }
    }
}

impl Root {
    /// Takes the events in order, then does once what they leave to do: what follows the messages of gasho-hub, after
    /// each run of them, and what follows any event, after the last. They are of the connection opened for `attempt`.
    pub(super) fn ws_events(
        &mut self,
        attempt: Attempt,
        events: impl IntoIterator<Item = ws::Event>,
        cx: &mut Context<Self>,
    ) {
        let mut after = AfterEvents::default();
        for event in events {
            if !matches!(event, ws::Event::Message(_)) {
                self.after_messages(&mut after, cx);
            }
            if let Some(event) = self.event_of(attempt, event) {
                self.take_event(event, &mut after, cx);
            }
        }
        self.after_messages(&mut after, cx);
        if !after.any {
            return;
        }
        trial::server_setup_follow(self, cx);
        if after.plugins_changed {
            self.apply_theme(cx);
            self.plugin_fields(cx);
        }
        if after.plugins_changed || after.machines_changed {
            trial::plugin_views_changed(self, cx);
        }
        if after.machines_changed {
            #[cfg(feature = "canary")]
            if let Screen::Connected(live) = &mut self.screen {
                live.question_bubbles.follow(&live.machines);
            }
            self.remember_worktrees(cx);
            self.forget_stop_said();
            self.settle_picks(cx);
            self.account_add_changed(cx);
            // Unknown until the first snapshot: the badge is left as it was (gasho-web's `watchBadge`).
            if let Screen::Connected(live) = &self.screen
                && live.machines.received
            {
                self.app_badge
                    .show(gasho_gpui::dashboard::waiting_count(&live.machines.list), cx);
            }
        }
        // Once those kept in the settings are in the list ([`Self::remember_worktrees`]).
        self.check_worktrees(cx);
        self.chat_sync(cx);
        // Before the open session's, which may be such a subtask: each is sent once.
        if after.sync_notification_reads {
            self.mark_read_what_needs_no_person(cx);
        }
        if after.restore {
            self.restore_selected(cx);
        }
        #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
        self.open_pressed_notification(cx);
        // A session has come to the worktree open without one (started elsewhere): it opens, as on gasho-web.
        if let Screen::Connected(live) = &self.screen
            && live.launcher_open(cx).is_none()
            && let Route::Worktree { machine, path } = &live.route
        {
            let key = worktree::key(machine, path);
            if live
                .machines
                .list
                .worktrees()
                .iter()
                .any(|e| e.key == key && !e.sessions.is_empty())
            {
                self.replacing(cx, |this, cx| this.visit_worktree(&key, true, cx));
            }
        }
        self.leave_closed_session(cx);
        if after.sync_notification_reads && !after.restore {
            self.mark_open_session_read(cx);
        }
        cx.notify();
    }

    /// What the messages taken since the last event of another kind leave to do on the open session and the terminal.
    pub(super) fn after_messages(&mut self, after: &mut AfterEvents, cx: &mut Context<Self>) {
        let Some(media_was) = after.media_was.take() else {
            return;
        };
        self.sync_forms(cx);
        let media_now = match &self.screen {
            Screen::Connected(live) => MediaState::of(live),
            _ => MediaState::default(),
        };
        let asked = std::mem::take(&mut after.media);
        let gone = !media_now.online && media_was.online;
        if gone && let Some(detail) = self.detail_ref() {
            detail.images_go();
        }
        if media_now.online && !media_was.online {
            self.read_failed_media_again(cx);
        } else if asked || media_now != media_was {
            self.fetch_media(cx);
        }
        self.sync_terminal(cx);
        #[cfg(feature = "canary")]
        self.sync_browser(cx);
    }

    /// The open session's page goes with the session closed (removed).
    pub(super) fn leave_closed_session(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && matches!(live.route, Route::Session { .. })
            && live.detail.is_none()
        {
            live.route = Route::Home;
            self.close_panel(cx);
        }
    }

    pub(super) fn take_event(&mut self, event: ws::Event, after: &mut AfterEvents, cx: &mut Context<Self>) {
        if matches!(event, ws::Event::Connected | ws::Event::Reconnecting { .. }) {
            self.answers_lost(after, cx);
            trial::server_setup_lost(self, cx);
        }
        if matches!(
            event,
            ws::Event::Connecting | ws::Event::Connected | ws::Event::Reconnecting { .. }
        ) {
            self.show_link();
        }
        if let ws::Event::Message(message) = &event
            && (trial::plugin_talk_message(self, message, cx)
                || trial::subtask_message(self, message, cx)
                || trial::monitor_message(self, message, cx)
                || trial::server_setup_message(self, message, cx))
        {
            return;
        }
        let devices_open = self.devices_open(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        match event {
            ws::Event::Connecting => {}
            ws::Event::Connected => {
                live.unreadable.clear();
                live.connection_lost(cx);
                // Before the open transcript is asked for (with the snapshot): gasho-hub takes them in order.
                live.send(&ClientToHub::Features {
                    features: FEATURES.to_vec(),
                })
                .ok();
                // As gasho-web: connecting again with the plugins screen open reads a catalog older than 10 minutes.
                if live.route == Route::Plugins {
                    live.send(&ClientToHub::PluginCatalogGet { refresh: false }).ok();
                }
                live.watching.forget();
                live.at_work.forget();
                live.sync_watch();
                self.remove_in_turn_lost();
                #[cfg(feature = "canary")]
                self.add_repo_lost(cx);
                self.clear_inflight_inputs(cx);
                self.resends_lost(cx);
                trial::plugin_views_connected(self, cx);
                trial::monitor_connection(self, cx);
                self.read_failed_media_again(cx);
                // gasho-web's `SessionHistory`: the past conversations open are read again as the connection comes back.
                if self.popover == Some(Popover::History) {
                    self.read_tab_history(cx);
                }
            }
            ws::Event::Reconnecting { .. } => {
                live.list_unread = false;
                live.senju.connection_lost();
                live.connection_lost(cx);
                self.remove_in_turn_lost();
                #[cfg(feature = "canary")]
                self.add_repo_lost(cx);
                self.clear_inflight_inputs(cx);
                self.resends_lost(cx);
                trial::plugin_views_lost(self, cx);
                trial::monitor_connection(self, cx);
                self.panel_connection_lost(cx);
                self.devices.update(cx, |devices, _| devices.page.connection_lost());
                self.together.connection_lost();
                self.change_plugins(cx, plugins::Plugins::connection_lost);
                self.change_settings(cx, settings::Settings::connection_lost);
                self.change_accounts(cx, accounts::Accounts::connection_lost);
                self.automations
                    .update(cx, |automations, _| automations.page.connection_lost());
                self.reactions_connection_lost();
                self.chat_disconnected(cx);
            }
            ws::Event::Message(message) => {
                // The plugins' views' trees and answers, and the answers to their app parts' calls.
                if matches!(
                    message,
                    HubToClient::PluginViewTree { .. }
                        | HubToClient::PluginViewResult { .. }
                        | HubToClient::PluginViewInvalidate { .. }
                        | HubToClient::PluginViewScreen { .. }
                        | HubToClient::PluginViewRefresh { .. }
                ) {
                    trial::plugin_view_message(self, &message, cx);
                    return;
                }
                if live.plugin_views.answer(&message) {
                    return;
                }
                if matches!(message, HubToClient::Dir { .. } | HubToClient::File { .. }) {
                    self.file_answered(message, cx);
                    return;
                }
                if matches!(message, HubToClient::GitGraph { .. }) {
                    self.panel_message(message, cx);
                    return;
                }
                if matches!(
                    message,
                    HubToClient::TerminalOpened { .. }
                        | HubToClient::TerminalOutput { .. }
                        | HubToClient::TerminalExit { .. }
                ) {
                    self.terminal_message(message, cx);
                    return;
                }
                #[cfg(feature = "canary")]
                if message.is_browser() {
                    self.browser_message(message, cx);
                    return;
                }
                after.media_was.get_or_insert_with(|| MediaState::of(live));
                let snapshot = matches!(message, HubToClient::Snapshot { .. });
                let chat_answer = (self.just_chat).update(cx, |view, _| view.page.hub_message(&message, snapshot));
                let restore = snapshot && std::mem::take(&mut self.restoring);
                after.restore |= restore;
                let machines_changed = matches!(
                    message,
                    HubToClient::Snapshot { .. } | HubToClient::Machine { .. } | HubToClient::MachineRemoved { .. }
                );
                after.sync_notification_reads |= machines_changed
                    || matches!(
                        message,
                        HubToClient::MachineSessions { .. } | HubToClient::Notification { .. }
                    );
                after.media |= matches!(
                    message,
                    HubToClient::TranscriptPage { .. } | HubToClient::TranscriptAppend { .. }
                );
                let check_panel_connection = machines_changed && self.panel != SidePanel::None;
                let panel_was_connected = check_panel_connection && live.panel_machine_connected();
                let were_connected = machines_changed.then(|| file_reads::connected(&live.machines));
                let encodings_were_taken = check_panel_connection && trial::file_encodings_taken(live);
                let device_count = live.machines.list.len();
                // A notification gasho-hub sends again is not news.
                if let HubToClient::Notification { notification } = &message
                    && !live.machines.notifications.iter().any(|n| n.id == notification.id)
                    && live.machines.notification_is_listed(notification)
                    && notify::should_show(
                        &self.notify,
                        &live.machines,
                        notification,
                        desktop_notices::in_front(desktop_notices::ONE_WINDOW, self.window_active, cx),
                    )
                {
                    Self::show_notification(&self.desktop, notification, &live.machines, cx);
                }
                let known = desktop_notices::known_before(&message, &live.machines);
                after.plugins_changed |= matches!(message, HubToClient::Plugins { .. } | HubToClient::Snapshot { .. });
                // What the machines did not take: of the open session, and the answers.
                let version = live.machines.list.version();
                let message = live.machines_take(message);
                if let Some(known) = known {
                    let in_front = desktop_notices::in_front(desktop_notices::ONE_WINDOW, self.window_active, cx);
                    Self::show_missed(&self.desktop, &self.notify, &known, &live.machines, in_front, cx);
                }
                after.machines_changed |= live.machines.list.version() != version;
                // A Reaction's run, as it starts and as it ends: kept while the Reactions are shown, else left as the
                // 「自動処理」 screen reads its records itself (4rtofl/Gasho.Epic#823).
                if let Some(HubToClient::AutomationRun { machine, run }) = &message
                    && reactions::shown(live)
                {
                    live.reaction_records.told(machine, (**run).clone());
                }
                if machines_changed {
                    let unified = gasho_gpui::trial::UNIFIED_ACCOUNTS;
                    self.accounts
                        .update(cx, |accounts, _| accounts.page.sync(&live.machines.list, unified));
                    if let Some(dialogs::Dialog::AccountAdd(d, _)) = &mut live.overlay.as_mut(cx).dialog {
                        d.sync(&live.machines.list);
                    }
                }
                // The accounts open read their usage again as they change.
                if machines_changed
                    && self
                        .accounts
                        .update(cx, |accounts, _| accounts.page.usage_to_read(&live.machines))
                {
                    live.read_account_usage(None);
                }
                if machines_changed {
                    live.forget_listed_starting();
                }
                if let Some(HubToClient::CommandResult {
                    machine,
                    request_id,
                    result,
                }) = &message
                {
                    self.accounts.update(cx, |accounts, _| {
                        accounts.page.result(&live.machines.list, machine, request_id, result);
                    });
                    self.automations.update(cx, |automations, _| {
                        automations.page.result(machine, request_id, result);
                    });
                    live.remember_starting(machine, result, cx.background_executor().now());
                }
                let reload_devices = devices_open && (snapshot || device_count != live.machines.list.len());
                let panel_connected = check_panel_connection && live.panel_machine_connected();
                let encodings_told = panel_connected && !encodings_were_taken && trial::file_encodings_taken(live);
                if machines_changed && self.menu.as_ref().is_some_and(|open| !open.menu.target_exists(live)) {
                    self.menu = None;
                }
                let answered = match &message {
                    Some(
                        HubToClient::CommandResult { request_id, result, .. }
                        | HubToClient::ServerResult { request_id, result }
                        | HubToClient::PluginResult { request_id, result },
                    ) => Some((request_id.clone(), result.clone())),
                    _ => None,
                };
                if snapshot {
                    live.list_unread = false;
                }
                let open = match &message {
                    Some(HubToClient::CommandResult { request_id, result, .. }) => live
                        .change_launcher(cx, |launcher| launcher.result(request_id, result))
                        .flatten(),
                    _ => None,
                };
                // A removal answered: the session's draft goes, and the page that shows it goes to the tab after it. One
                // a tab's "×" removed at once that failed is told at the top of the screen.
                let mut remove_failed = None;
                let mut removed_session = None;
                let mut leave_to = None;
                if let Some(HubToClient::CommandResult { request_id, result, .. }) = &message {
                    match live.removal_answered(request_id, result) {
                        Some(dialogs::RemovalAnswer::Removed { key, after }) => {
                            removed_session = Some(key);
                            leave_to = after;
                        }
                        Some(dialogs::RemovalAnswer::Failed(notice)) => remove_failed = notice,
                        None => {}
                    }
                }
                // A session the tabs' "+" started opens, while the page it was begun on shows; a folder it asks to trust
                // is left to the launcher.
                let mut tab_launched = None;
                if let Some(HubToClient::CommandResult { request_id, result, .. }) = &message
                    && let Some(launch) = live.tab_launch.take_if(|l| l.request_id == *request_id)
                    && launch.page == live.route
                {
                    tab_launched = Some((launch, result.clone()));
                }
                let heading_launched = match &message {
                    Some(HubToClient::CommandResult { request_id, result, .. })
                        if live.heading_launch.as_ref().is_some_and(|l| l.answers(request_id)) =>
                    {
                        Some((request_id.clone(), result.clone()))
                    }
                    _ => None,
                };
                let resent = message.as_ref().map(|m| live.resent_files(m)).unwrap_or_default();
                let taken = match &message {
                    Some(HubToClient::CommandResult { request_id, result, .. }) if result.ok => {
                        Some(request_id.clone())
                    }
                    _ => None,
                };
                if snapshot {
                    live.snapshot_for_detail();
                }
                let transcript_changed = message.is_some_and(|m| live.message_for_detail(m));
                if let Some(request_id) = taken
                    && live.detail.as_ref().is_some_and(|d| {
                        (d.answers.values()).any(|a| matches!(a, Answer::Sent { request_id: r } if *r == request_id))
                    })
                {
                    Self::forget_answered(request_id, cx);
                }
                live.follow_open_session();
                let leave_to = leave_to.or_else(|| live.route_from_removed());
                live.sync_watch();
                let open_next = live.detail.as_mut().and_then(|d| d.open_next.take());
                if let Some(route) = leave_to {
                    live.hand_tab_launch(&route);
                    self.replacing(cx, |this, cx| this.restore_route(route, cx));
                }
                if after.machines_changed {
                    self.follow_cleared(cx);
                }
                // The runs are read again as an automation runs, or a working server comes or goes.
                if after.machines_changed {
                    self.sync_automation_runs(cx);
                    self.sync_reactions(cx);
                }
                if let Some(key) = removed_session {
                    self.pending_inputs.remove(&key);
                    self.update_composer(cx, |composer| composer.forget_session(&key));
                    #[cfg(feature = "canary")]
                    self.browser(cx).update(cx, |browser, _| browser.forget_comments(&key));
                }
                if transcript_changed {
                    self.settle_open_pending(cx);
                    self.show_asked_post(cx);
                }
                if self.sync_pending_for_machines(cx) {
                    self.schedule_pending_cleanup(cx);
                }
                if let Some(were_connected) = were_connected {
                    self.files_lost_with(&were_connected, cx);
                }
                if panel_was_connected && !panel_connected {
                    // The panel says the working server is offline, as gasho-web's, without an error of its own.
                    self.stop_panel_loads(cx);
                }
                if let Some(error) = remove_failed {
                    self.notice = Some(error);
                }
                if let Some((machine, session_id)) = open_next {
                    self.open_session(&machine, &session_id, cx);
                }
                if let Some((request_id, result)) = heading_launched {
                    self.heading_launched(&request_id, &result, cx);
                }
                if let Some((tab, result)) = tab_launched {
                    match (&result.session_id, result.ok) {
                        // Started without a default its agent does not offer: said at the top of the session it goes to.
                        (Some(session_id), true) => {
                            self.open_session(&tab.launch.machine, session_id, cx);
                            if let Some(warning) = result.warning.clone() {
                                self.notice = Some(warning.into());
                            }
                        }
                        // Claude Code asks whether to trust the folder: the launcher asks it, with what Claude Code
                        // warned of, and 「信頼して起動する」 there starts the same session (gasho-web's `onAskTrust`).
                        _ if result.needs_trust => {
                            self.open_failed_launch(tab.launch, None, result.trust_warnings.clone(), cx)
                        }
                        (_, true) => {}
                        (_, false) => {
                            let why = (result.error.clone()).unwrap_or_else(|| i18n::text("app-not-launched").into());
                            if tab.handed {
                                let said = i18n::text_with(
                                    "app-not-launched-in",
                                    [("worktree", tab.title.as_str().into()), ("why", why.into())],
                                );
                                self.notice = Some(said.into());
                            } else if let Screen::Connected(live) = &mut self.screen {
                                live.tab_launch_error = Some(why.into());
                            }
                        }
                    }
                }
                if let Some((machine, session_id)) = open {
                    self.open_session(&machine, &session_id, cx);
                }
                if !resent.is_empty() {
                    after.media = true;
                    if let Some(detail) = self.detail_mut() {
                        for path in resent {
                            detail.media.forget(&path);
                            trial::forget_cover(detail, &path);
                        }
                    }
                    // Only Gasho Canary reads those offered as files again, which are not read with those shown.
                    #[cfg(feature = "canary")]
                    self.read_viewed_image(cx);
                }
                if let Some((request_id, result)) = answered {
                    #[cfg(feature = "canary")]
                    {
                        g2rusl::answered(self, &request_id, &result, cx);
                        self.scheduled_result(&request_id, &result, cx);
                        self.handoff_result(&request_id, &result, cx);
                        self.trust_result(&request_id, &result, cx);
                        self.add_repo_result(&request_id, &result, cx);
                    }
                    self.handle_input_result(&request_id, &result, cx);
                    self.resend_result(&request_id, &result, cx);
                    self.tool_result(&request_id, &result, cx);
                    self.left_launcher_result(&request_id, &result, cx);
                    self.dialog_result(&request_id, &result, cx);
                    self.remove_in_turn_result(&request_id, &result, cx);
                    self.senju_result(&request_id, &result, cx);
                    self.clone_palette_result(&request_id, &result, cx);
                    self.github_refs_result(&request_id, &result, cx);
                    self.panel_file_result(&request_id, &result, cx);
                    self.devices_result(&request_id, &result, cx);
                    self.plugins_result(&request_id, &result, cx);
                    self.settings_result(&request_id, &result, cx);
                    self.place_result(&request_id, &result, cx);
                    self.worktree_history_result(&request_id, &result, cx);
                    self.reactions_result(&request_id, &result, cx);
                    self.pin_result(&request_id, &result, cx);
                    self.chat_command_result(&request_id, &result, cx);
                }
                if let Some((id, result)) = chat_answer {
                    self.chat_plugin_result(&id, result, cx);
                }
                self.update_all_step(cx);
                if snapshot {
                    self.terminal_snapshot(cx);
                }
                if reload_devices {
                    self.devices_reload(cx);
                }
                if panel_connected && (snapshot || !panel_was_connected) && !trial::file_encodings_awaited(self, cx) {
                    trial::panel_file_read_again(self, cx);
                    self.reload_panel(cx);
                } else if encodings_told {
                    trial::file_encodings_told(self, cx);
                }
            }
            ws::Event::Unauthorized => self.signed_out_by_hub(cx),
            ws::Event::Protocol(mismatch) => live.protocol = mismatch,
            ws::Event::Unreadable(unreadable) => {
                live.list_unread |= unreadable.is_snapshot();
                if live.unreadable.insert(unreadable.clone()) {
                    eprintln!("{unreadable}");
                }
            }
        }
        after.any = true;
        self.leave_closed_session(cx);
    }
}
