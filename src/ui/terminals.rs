// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The terminals of the window, beside the conversation and in the plugins' views: opened, closed and given what
//! gasho-hub says of them by the window's one [`TerminalController`], which alone knows whose an answer is. Each is
//! drawn by its [`Panel`], in [`super::terminal`].

use gasho_gpui::state::{ClientToHub, HubToClient, not_connected};
use gasho_gpui::terminal::Terminal;
use gasho_gpui::terminal_controller::{Folder, RequestId, TerminalController, TerminalKey};
use gpui::{App, Context, Entity};

use super::terminal::Panel;
use super::{Link, Root, Screen, trial};

/// A [`Panel`]'s own terminal among the window's. It has none once the panel left the screen, though what was drawn
/// before may still be pressed or typed in.
pub(super) struct Own {
    controller: Entity<TerminalController>,
    key: TerminalKey,
}

impl Own {
    /// A terminal `plugin` shows, waiting to be opened.
    pub(super) fn new(controller: &Entity<TerminalController>, plugin: String, cx: &mut App) -> Self {
        Self {
            controller: controller.clone(),
            key: controller.update(cx, |terminals, _| terminals.add(plugin)),
        }
    }

    pub(super) fn get<'a>(&self, cx: &'a App) -> Option<&'a Terminal> {
        self.controller.read(cx).terminal(self.key)
    }

    /// `act` done to it.
    pub(super) fn change<T>(&self, cx: &mut App, act: impl FnOnce(&mut Terminal) -> T) -> Option<T> {
        self.controller
            .update(cx, |terminals, _| terminals.terminal_mut(self.key).map(act))
    }

    /// It is off the screen: what to send.
    #[must_use = "gasho-hub is to be sent it"]
    pub(super) fn leave(&self, cx: &mut App) -> Option<ClientToHub> {
        self.controller.update(cx, |terminals, _| terminals.remove(self.key))
    }

    pub(super) fn open(&self, folder: Folder, cx: &mut App) -> Option<(RequestId, ClientToHub)> {
        self.controller
            .update(cx, |terminals, _| terminals.open(self.key, folder))
    }

    pub(super) fn not_sent(&self, request: &RequestId, error: String, cx: &mut App) {
        self.controller
            .update(cx, |terminals, _| terminals.not_sent(request, error));
    }

    /// Whether it failed as no answer to `request` came in time.
    pub(super) fn timed_out(&self, request: &RequestId, cx: &mut App) -> bool {
        self.controller
            .update(cx, |terminals, _| terminals.timed_out(request))
            .is_some()
    }
}

impl Root {
    /// The terminals on the screen: the one beside the conversation, and those in the plugins' views.
    fn terminals(&self, cx: &App) -> Vec<Entity<Panel>> {
        let of_views = trial::plugin_terminals(self).map(|(panel, _)| panel);
        self.dock.read(cx).terminal.iter().chain(of_views).cloned().collect()
    }

    /// Opens the terminals that wait to be and can be now.
    pub(super) fn sync_terminal(&mut self, cx: &mut Context<Self>) {
        for panel in self.terminals(cx) {
            self.open_waiting(&panel, cx);
        }
    }

    pub(super) fn open_waiting(&self, panel: &Entity<Panel>, cx: &mut Context<Self>) {
        let of = panel.read(cx);
        if !of.waits(cx) || self.terminal_problem(of).is_some() {
            return;
        }
        let Some((machine, session)) = self.terminal_session(of) else {
            return;
        };
        let folder = Folder {
            machine: machine.to_owned(),
            session_id: session.to_owned(),
        };
        panel.update(cx, |panel, cx| {
            let Some((request, message)) = panel.own.open(folder, cx) else {
                return;
            };
            match self.send_terminal(&message) {
                Ok(()) => panel.asked(request, cx),
                Err(error) => panel.own.not_sent(&request, error.to_string(), cx),
            }
            cx.notify();
        });
    }

    pub(super) fn send_terminal(&self, message: &ClientToHub) -> Result<(), gasho_gpui::hub::Error> {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            return live.send(message);
        }
        Err(gasho_gpui::hub::Error::Other(not_connected().into()))
    }

    pub(super) fn terminal_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        let was_open = self.terminal_open(cx);
        let received = (self.terminal_controller).update(cx, |terminals, _| terminals.receive(message));
        if let Some(key) = received.terminal
            && let Some(panel) = (self.terminals(cx).into_iter()).find(|panel| panel.read(cx).own.key == key)
        {
            panel.update(cx, |panel, cx| panel.received(received.shell_ended, cx));
        }
        for reply in received.replies {
            if self.send_terminal(&reply).is_err() {
                break;
            }
        }
        // The button that ends the shell is then in the top bar, which [`Root`] draws.
        if self.panel_alone() && self.terminal_open(cx) != was_open {
            cx.notify();
        }
    }

    /// Whether the shell of the terminal beside the conversation is open.
    fn terminal_open(&self, cx: &App) -> bool {
        (self.dock.read(cx).terminal.as_ref()).is_some_and(|panel| panel.read(cx).id(cx).is_some())
    }

    pub(super) fn terminal_disconnected(&mut self, cx: &mut Context<Self>) {
        (self.terminal_controller).update(cx, |terminals, _| terminals.disconnected());
        for panel in self.terminals(cx) {
            panel.update(cx, Panel::disconnected);
        }
    }

    pub(super) fn terminal_snapshot(&mut self, cx: &mut Context<Self>) {
        for panel in self.terminals(cx) {
            panel.update(cx, Panel::known_again);
        }
    }

    pub(super) fn detach_terminal(&mut self, cx: &mut App) {
        if let Some(panel) = self.dock.update(cx, |dock, _| dock.terminal.take()) {
            self.leave_terminal(&panel, cx);
        }
    }

    /// The terminal `panel` is no longer on the screen: its shell goes on without it.
    pub(super) fn leave_terminal(&self, panel: &Entity<Panel>, cx: &mut App) {
        if let Some(close) = panel.update(cx, |panel, cx| panel.own.leave(cx)) {
            self.send_terminal(&close).ok();
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{AppContext as _, TestAppContext};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::sidebar::heading::tests::connect_to;
    use super::super::tests::{hub_event, root_for_test};
    use super::*;

    // As the views' go with the screen they are on as the sign-in ends: one kept would take the answer, and nothing
    // would close the terminal it brings.
    #[gpui::test]
    fn a_terminal_dropped_without_being_closed_is_kept_no_longer(app: &mut TestAppContext) {
        let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        let (sent, controller) = root.update(cx, |root, cx| {
            let sent = connect_to(root, vec!["terminal.close"], cx);
            (sent, root.terminal_controller.clone())
        });
        let folder = Folder {
            machine: "m1".into(),
            session_id: "s1".into(),
        };
        let panel = cx.update(|_, cx| {
            let focus = cx.focus_handle();
            cx.new(|cx| Panel::new((root.downgrade(), &controller), "p".into(), None, None, focus, cx))
        });
        let (key, request) = panel.update(cx, |panel, cx| {
            let (request, _) = panel.own.open(folder, cx).expect("it waits to be opened");
            (panel.own.key, request)
        });
        assert!(controller.read_with(cx, |terminals, _| terminals.terminal(key).is_some()));

        cx.update(|_, _| drop(panel));
        cx.run_until_parked();
        assert!(controller.read_with(cx, |terminals, _| terminals.terminal(key).is_none()));
        let opened =
            json!({"type": "terminal.opened", "requestId": request.as_str(), "machine": "m1", "terminal": "t1"});
        root.update(cx, |root, cx| root.ws_event(hub_event(opened), cx));
        assert_eq!(sent().expect("it is closed")["terminal"], "t1");
    }
}
