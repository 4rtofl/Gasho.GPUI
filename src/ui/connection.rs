// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app's connection to its gasho-hub: does what the [`ConnectionController`] asks for, and shows what came of it.
//! Whether anyone is signed in, and where, is the controller's alone to say. The server tried again by itself is in
//! [`super::reconnect`].

use std::path::PathBuf;

use gasho_gpui::connection_controller::{self, Attempt, ConnectionController, HubEndpoint, Phase, Step};
use gasho_gpui::direct;
use gasho_gpui::hub::{self, Error};
use gasho_gpui::i18n;
use gasho_gpui::session::{self, Connected};
use gasho_gpui::ws;
use gpui::{Context, Task};

use super::overlay_host::OverlayHost;
use super::{Link, NAME, Root, Screen, URL, accounts, auth, dock_panel, just_chat, settings, touch, trial};

// Not Debug: it holds the device's token.
pub(super) struct Connection {
    pub(super) controller: ConnectionController<HubEndpoint>,
    /// What the field of the server's URL held as that server could not be reached: it is not tried while the field
    /// holds another.
    pub(super) tried: String,
    /// The wait for the next try, or that try, which unlike [`Root::task`] leaves the buttons to be pressed. Dropped, it
    /// is over.
    pub(super) trying: Option<Task<()>>,
    /// The direct way left to register (Gasho Canary's).
    pub(super) left_direct: trial::LeftDirect,
    /// The attempt [`Root::ws_event`]'s events are of.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) opened: Option<Attempt>,
}

/// What an answer left to do.
enum Taken {
    Next(Step),
    /// It ended the sign-in, or there is none.
    SignedOut,
    /// Nothing: it is of an attempt that is over.
    Late,
}

impl Connection {
    /// As the app starts: the first step is the check of the saved registration.
    pub(super) fn start() -> (Self, Step) {
        let (controller, step) = ConnectionController::start(HubEndpoint::Saved);
        let connection = Self {
            controller,
            tried: String::new(),
            trying: None,
            left_direct: trial::LeftDirect::default(),
            #[cfg(all(test, target_os = "linux"))]
            opened: None,
        };
        (connection, step)
    }

    /// Who is signed in, and where: someone as long as [`Screen::Connected`] shows.
    pub(super) fn connected(&self) -> Option<&Connected> {
        self.controller.connected()
    }

    /// Signed in as `connected`, with `/ws/client` open.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn online_for_test(connected: Connected) -> Self {
        let (mut connection, step) = Self::start();
        let Step::Check(attempt) = step else {
            unreachable!("it starts with the check")
        };
        let Some(Step::Open(opened)) = connection.controller.checked(attempt, Ok(Some(connected))) else {
            unreachable!("the registration is known")
        };
        let _ = connection.controller.event(opened, ws::Event::Connected);
        connection.opened = Some(opened);
        connection
    }

    /// Has the device signed in at `server` in place of where it is.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn move_for_test(&mut self, server: String) {
        let connected = Connected {
            server,
            ..self.connected_for_test().clone()
        };
        *self = Self::online_for_test(connected);
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn connected_for_test(&self) -> &Connected {
        self.connected().expect("the tests' device is signed in")
    }

    fn take(&mut self, answer: impl FnOnce(&mut ConnectionController<HubEndpoint>) -> Option<Step>) -> Taken {
        let signed_out = |phase: &Phase| matches!(phase, Phase::SignedOut { .. });
        let was_out = signed_out(self.controller.phase());
        match answer(&mut self.controller) {
            Some(step) => Taken::Next(step),
            None if !was_out && signed_out(self.controller.phase()) => Taken::SignedOut,
            None => Taken::Late,
        }
    }
}

impl Root {
    pub(super) fn take_step(&mut self, step: Step, cx: &mut Context<Self>) {
        match step {
            Step::Check(attempt) => self.check(attempt, cx),
            Step::Wait(attempt) => self.wait_to_try(attempt, cx),
            Step::Open(attempt) => self.open_ws(attempt, cx),
            Step::Probe => {
                if let Screen::Connected(live) = &self.screen
                    && let Some((client, _)) = &live.ws
                {
                    client.check();
                }
            }
            // Of `pair` and `logout`, which do them with what was written and where it was pressed.
            Step::Register(_) | Step::SignOut(_) => {}
        }
    }

    fn check(&mut self, attempt: Attempt, cx: &mut Context<Self>) {
        if matches!(self.connection.controller.phase(), Phase::Retrying { .. }) {
            self.try_again(attempt, cx);
            return;
        }
        self.screen = Screen::Connecting;
        let provider = self.connection.controller.provider().clone();
        self.run(
            cx,
            move |agent, path| async move { connection_controller::check(&agent, &path, &provider).await },
            move |this, result, cx| this.checked(attempt, result, cx),
        );
    }

    /// What the check of the saved registration came to, asked for or tried by itself.
    pub(super) fn checked(
        &mut self,
        attempt: Attempt,
        result: Result<Option<Connected>, Error>,
        cx: &mut Context<Self>,
    ) {
        match self.connection.take(|controller| controller.checked(attempt, result)) {
            Taken::Next(step @ Step::Open(_)) => {
                self.connected(cx);
                self.take_step(step, cx);
                #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
                self.ask_to_allow_notices(cx);
            }
            Taken::Next(step) => {
                if let Phase::Retrying { why, .. } = self.connection.controller.phase() {
                    // The screen's heading says that nothing answers.
                    self.message = (*why != Error::Unreachable).then(|| why.to_string().into());
                }
                self.screen = Screen::Retry;
                self.connection.tried = self.value(URL, cx);
                self.take_step(step, cx);
            }
            Taken::SignedOut => {
                self.show_register();
                trial::open_server_setup(self, cx);
            }
            Taken::Late => {}
        }
    }

    /// The screen to register at, with why the device is to, if it was signed in or tried to be.
    fn show_register(&mut self) {
        if let Phase::SignedOut { why: Some(why) } = self.connection.controller.phase() {
            self.message = Some(why.to_string().into());
        }
        self.screen = Screen::Pair;
    }

    /// Connects again with the saved token, at the URL in the form.
    pub(super) fn retry(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() || self.composing(&[URL], cx) {
            return;
        }
        let url = self.value(URL, cx);
        let Some(step) = self.connection.controller.retry(HubEndpoint::Url(url)) else {
            return;
        };
        self.connection.trying = None;
        self.message = None;
        self.take_step(step, cx);
    }

    pub(super) fn back_to_pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.connection.controller.back_to_register();
        self.connection.trying = None;
        self.message = None;
        self.screen = Screen::Pair;
        cx.notify();
    }

    pub(super) fn pair(&mut self, cx: &mut Context<Self>) {
        // gasho-web's 「登録する」 is not pressed until every box and the name are filled.
        if self.task.is_some() || self.composing(&[URL, NAME], cx) || !self.pair_ready(cx) {
            return;
        }
        let Some(Step::Register(attempt)) = self.connection.controller.register() else {
            return;
        };
        let [url, name] = [URL, NAME].map(|i| self.value(i, cx));
        let code = auth::dashed(&self.code_value(cx));
        self.message = None;
        let by_touch = touch::on();
        self.run(
            cx,
            move |agent, path| async move {
                let paired = direct::pair(&agent, &path, &url, &name, &code).await;
                if by_touch && matches!(paired, Err(Error::Other(_))) && hub::shuts_out(&agent, &url).await {
                    return Err(Error::Other(i18n::text(auth::SHUT_OUT).into()));
                }
                paired
            },
            move |this, result, cx| this.registered(attempt, result, cx),
        );
    }

    pub(super) fn registered(&mut self, attempt: Attempt, result: Result<Connected, Error>, cx: &mut Context<Self>) {
        match self
            .connection
            .take(|controller| controller.registered(attempt, result))
        {
            Taken::Next(step) => {
                if let Some(code) = &self.code {
                    code.update(cx, |code, cx| code.set_value("", cx));
                }
                trial::registered_from_direct(self, cx);
                self.connected(cx);
                self.take_step(step, cx);
            }
            Taken::SignedOut => {
                // The server may be the one wrong, unless it answered: its URL is shown to check.
                self.show_server |= !matches!(
                    self.connection.controller.phase(),
                    Phase::SignedOut {
                        why: Some(Error::Refused(_))
                    }
                );
                self.show_register();
            }
            Taken::Late => {}
        }
    }

    /// Signs this device out, revoking its registration. `in_dialog`: from the dialog that revokes it, which keeps why
    /// it could not.
    pub(super) fn logout(&mut self, in_dialog: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let Some(Step::SignOut(attempt)) = self.connection.controller.sign_out() else {
            return;
        };
        self.message = None;
        // The connection is closed before the token is revoked, off the window's thread: else gasho-hub could take
        // the logout first and cut the connection with 4401.
        let client = match &mut self.screen {
            Screen::Connected(live) => live.ws.take().map(|(client, _events)| client),
            _ => None,
        };
        self.show_link();
        let logout = move |agent: hub::Agent, path: PathBuf| async move {
            if let Some(client) = client {
                client.join();
            }
            session::logout(&agent, &path).await
        };
        self.panel_connection_lost(cx);
        self.change_settings(cx, settings::Settings::connection_lost);
        self.change_accounts(cx, accounts::Accounts::connection_lost);
        self.automations
            .update(cx, |automations, _| automations.page.connection_lost());
        self.reactions_connection_lost();
        self.sidebar_view.as_mut(cx).placing.clear();
        self.run(cx, logout, move |this, result, cx| {
            this.signed_out(attempt, result, in_dialog, cx)
        });
    }

    fn signed_out(&mut self, attempt: Attempt, result: Result<(), Error>, in_dialog: bool, cx: &mut Context<Self>) {
        match self
            .connection
            .take(|controller| controller.signed_out(attempt, &result))
        {
            Taken::SignedOut => {
                self.overlay.update(cx, OverlayHost::reset);
                self.notice = None;
                match self.connection.left_direct.server().map(str::to_owned) {
                    Some(way) => {
                        self.keep_written(cx);
                        self.written_on = Some(way);
                    }
                    None => self.forget_written(cx),
                }
                self.leave_screens(cx);
                self.show_register();
            }
            Taken::Next(step) => {
                if let Err(e) = result
                    && !(in_dialog && self.device_refused(e.to_string().into(), cx))
                {
                    let error = ("error", e.to_string().into());
                    self.notice = Some(i18n::text_with("app-log-out-failed", [error]).into());
                }
                self.take_step(step, cx);
            }
            Taken::Late => {}
        }
        trial::server_setup_signed_out(self, cx);
    }

    /// `event` of the connection opened for `attempt`, unless that one is over.
    pub(super) fn event_of(&mut self, attempt: Attempt, event: ws::Event) -> Option<ws::Event> {
        // Read first: a 4401 ends the sign-in, and the server's URL goes with it.
        let ended_at = (self.connection.connected())
            .filter(|_| matches!(event, ws::Event::Unauthorized))
            .map(|connected| connected.server.clone());
        let event = self.connection.controller.event(attempt, event)?;
        if ended_at.is_some() {
            self.written_on = ended_at;
        }
        Some(event)
    }

    /// gasho-hub ended this device's registration, by a 4401.
    pub(super) fn signed_out_by_hub(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, settings::Settings::connection_lost);
        self.sidebar_view.as_mut(cx).placing.clear();
        self.overlay.update(cx, OverlayHost::reset);
        self.notice = None;
        self.keep_written(cx);
        self.leave_screens(cx);
        self.show_register();
        if let Some(server) = self.written_on.clone() {
            trial::signed_out_by_daemon(self, &server, cx);
        }
    }

    /// Empties the screens of who is no longer signed in.
    fn leave_screens(&mut self, cx: &mut Context<Self>) {
        self.outside_notices.clear();
        self.close_panel(cx);
        self.dock.update(cx, dock_panel::DockView::reset);
        self.devices_reset(cx);
        self.plugins_reset(cx);
        self.accounts.update(cx, accounts::AccountsView::reset);
        self.just_chat.update(cx, just_chat::JustChatView::reset);
        self.launch.reset(cx);
    }

    /// Opens `/ws/client` for the connected screen, its events taken to [`Self::ws_events`].
    fn open_ws(&mut self, attempt: Attempt, cx: &mut Context<Self>) {
        let (Screen::Connected(live), Some(connected)) = (&mut self.screen, self.connection.controller.connected())
        else {
            return;
        };
        #[cfg(all(test, target_os = "linux"))]
        {
            self.connection.opened = Some(attempt);
        }
        let (tx, rx) = async_channel::unbounded();
        let client = ws::Client::start_checked(
            &connected.server,
            &connected.device,
            ws::Options::default(),
            self.agent.clone(),
            move |event| {
                tx.try_send(event).ok();
            },
        );
        match client {
            Ok(client) => {
                let task = cx.spawn(async move |this, cx| {
                    while let Ok(event) = rx.recv().await {
                        // Those that came meanwhile are taken with it, so that what they leave to do is done once.
                        let queued = rx.len();
                        let events = std::iter::once(event).chain((0..queued).filter_map(|_| rx.try_recv().ok()));
                        if this.update(cx, |this, cx| this.ws_events(attempt, events, cx)).is_err() {
                            return;
                        }
                    }
                });
                live.ws = Some((client, task));
            }
            Err(e) => {
                self.connection.controller.not_opened(attempt);
                self.notice = Some(e.to_string().into());
            }
        }
        self.show_link();
    }

    /// The one place that writes [`super::Live::link`], from what the controller says of the connection.
    pub(super) fn show_link(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.link = match self.connection.controller.phase() {
            Phase::Connected { link, .. } => match link {
                connection_controller::Link::Connecting => Link::Connecting,
                connection_controller::Link::Online => Link::Online,
                connection_controller::Link::Reconnecting => Link::Reconnecting,
            },
            _ => Link::Stopped,
        };
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// Starts anew, as the app does.
    pub(super) fn connect(&mut self, cx: &mut Context<Self>) {
        let (connection, step) = Connection::start();
        self.connection = connection;
        self.take_step(step, cx);
    }

    /// The check of the saved registration, as the app starts, answered with `result`.
    pub(super) fn connect_done(&mut self, result: Result<Option<Connected>, Error>, cx: &mut Context<Self>) {
        let (connection, step) = Connection::start();
        self.connection = connection;
        let Step::Check(attempt) = step else {
            unreachable!("it starts with the check")
        };
        self.checked(attempt, result, cx);
    }

    /// On the screen to register at, with no one signed in.
    pub(super) fn signed_out_for_test(&mut self) {
        if let Some(opened) = self.connection.opened {
            let _ = self.connection.controller.event(opened, ws::Event::Unauthorized);
        }
        self.screen = Screen::Pair;
    }

    /// Registers the device as `connected`, after it is signed out of where it is.
    pub(super) fn register_for_test(&mut self, connected: Connected, cx: &mut Context<Self>) {
        self.signed_out_for_test();
        let Some(Step::Register(attempt)) = self.connection.controller.register() else {
            unreachable!("the device is signed out")
        };
        self.registered(attempt, Ok(connected), cx);
    }

    /// An event of the connection open now.
    pub(super) fn ws_event(&mut self, event: ws::Event, cx: &mut Context<Self>) {
        self.ws_events_for_test([event], cx);
    }

    /// Events of it that came together.
    pub(super) fn ws_events_for_test(&mut self, events: impl IntoIterator<Item = ws::Event>, cx: &mut Context<Self>) {
        let opened = self.connection.opened.expect("a connection was opened");
        self.ws_events(opened, events, cx);
    }
}
