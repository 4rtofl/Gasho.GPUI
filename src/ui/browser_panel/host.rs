// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the window does for the IntegratedBrowser: it opens and closes its panel, sends what [`Browser`] asks, hands it
//! what gasho-hub tells, and has its dialog. The state of the browser itself is all [`Browser`]'s; that its panel is the
//! one open is the window's, as the width of the panel is.

use std::time::Duration;

use gasho_gpui::browser::Request;
use gasho_gpui::i18n;
use gasho_gpui::state::{CLAUDE, ClientToHub, HubToClient};
use gasho_gpui_ui_kit::confirm::Confirmed;
use gpui::{App, Context, Entity, Window, WindowVisibility};

use super::super::anim::Slots;
use super::super::dialogs::{BrowserData, Dialog, refused};
use super::super::input::TextInput;
use super::super::{Link, Root, Screen, SidePanel};
use super::{Browser, NO_ANSWER, Of};

/// How long the data is waited to be cleared.
const CLEARED: Duration = Duration::from_secs(30);

/// What the panel is drawn from besides what [`Browser`] keeps.
pub(super) struct Around {
    /// It is in the conversation's place, the window being narrow.
    pub(super) alone: bool,
    /// An image or a file is open over the whole window.
    pub(super) viewing: bool,
    /// Why the working server cannot open a browser now.
    pub(super) unavailable: Option<String>,
    /// The working server's name.
    pub(super) machine: String,
    /// The agent of the session whose browser it is.
    pub(super) agent: String,
    /// How wide the whole panel is, with what it has beside the page.
    pub(super) width: f32,
    /// Ctrl+Enter sends what is written in the message box, and Enter breaks the line.
    pub(super) ctrl_enter_send: bool,
    /// Where what goes on moving in it is laid out.
    pub(super) layer: Slots,
}

impl Around {
    /// For `browser`, which [`Root`] cannot read as it is drawn.
    pub(super) fn of(root: &Root, browser: &Browser) -> Self {
        let dock = root.dock_as(browser.full, browser.beside_page(), root.room());
        Self {
            alone: root.panel_alone(),
            viewing: root.viewing(),
            unavailable: root.browser_unavailable(),
            machine: root.browser_machine(),
            agent: root.browser_agent().to_owned(),
            width: dock.map_or(root.sidebar.window_width, |dock| dock.width),
            ctrl_enter_send: root.ctrl_enter_send && gasho_gpui::trial::CTRL_ENTER_SEND,
            layer: root.parts.dock_motion.clone(),
        }
    }
}

impl Root {
    pub(in crate::ui) fn browser(&self, cx: &App) -> Entity<Browser> {
        self.dock.read(cx).browser.clone()
    }

    /// Reads the pages opened of late, kept beside the settings.
    pub(in crate::ui) fn read_recent_pages(&self, cx: &mut Context<Self>) {
        if let Ok(path) = &self.path {
            self.browser(cx).update(cx, |browser, _| browser.read_recent(path));
        }
    }

    pub(in crate::ui) fn browser_shown(&self) -> bool {
        self.panel == SidePanel::Browser && self.panel_session().is_some()
    }

    /// The session whose browser the panel would show.
    fn browser_session(&self) -> Option<Of> {
        self.panel_session().map(|(m, s)| (m.to_owned(), s.to_owned()))
    }

    /// The button in the session's header: it opens the browser beside the conversation, or closes it.
    pub(in crate::ui) fn toggle_browser(&mut self, cx: &mut Context<Self>) {
        if self.panel == SidePanel::Browser {
            self.close_panel(cx);
        } else {
            self.open_panel(SidePanel::Browser, cx);
        }
    }

    /// The panel shows no browser any more.
    pub(in crate::ui) fn browser_left(&mut self, cx: &mut Context<Self>) {
        self.browser(cx).update(cx, Browser::left);
    }

    /// The session goes from the screen, and its browser with it: it comes back with the session.
    pub(in crate::ui) fn browser_goes_with_session(&mut self, cx: &mut Context<Self>) {
        if self.panel == SidePanel::Browser
            && let Some(of) = self.browser_session()
        {
            self.browser(cx).update(cx, |browser, _| browser.left_open.insert(of));
        }
    }

    /// The session is back on the screen. Not in a narrow window, where the browser would hide it.
    pub(in crate::ui) fn browser_comes_back(&mut self, cx: &mut Context<Self>) {
        let Some(of) = self.browser_session() else {
            return;
        };
        let was_open = self.browser(cx).update(cx, |browser, _| browser.left_open.remove(&of));
        if was_open && self.panel == SidePanel::None && !self.sidebar.narrow {
            self.replacing(cx, |this, cx| this.open_panel(SidePanel::Browser, cx));
        }
    }

    /// Whether `request` went to gasho-hub.
    pub(super) fn browser_send(&self, request: Request) -> bool {
        matches!(&self.screen, Screen::Connected(live)
            if matches!(live.link, Link::Online) && live.send(&ClientToHub::Browser(request)).is_ok())
    }

    pub(in crate::ui) fn browser_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        if let HubToClient::BrowserDataCleared(cleared) = message {
            self.browser_data_answered(&cleared.request_id, cleared.error, cx);
        } else {
            self.browser(cx).update(cx, |browser, cx| browser.message(message, cx));
        }
    }

    /// The connection to gasho-hub was lost.
    pub(in crate::ui) fn browser_disconnected(&mut self, cx: &mut Context<Self>) {
        self.browser(cx).update(cx, Browser::disconnected);
    }

    /// The working server is there again, or the person asks again.
    pub(in crate::ui) fn reload_browser(&mut self, cx: &mut Context<Self>) {
        self.browser(cx).update(cx, |browser, cx| {
            if matches!(browser.view, super::View::Failed(_)) {
                browser.view = super::View::Waiting;
            }
            cx.notify();
        });
        self.sync_browser(cx);
    }

    /// Opens the view, once the panel is laid out and the working server is there.
    pub(in crate::ui) fn sync_browser(&mut self, cx: &mut Context<Self>) {
        if self.panel != SidePanel::Browser {
            return;
        }
        let Some(of) = self.browser_session() else {
            return;
        };
        let available = self.browser_unavailable().is_none();
        self.browser(cx)
            .update(cx, |browser, cx| browser.follow(of, available, cx));
    }

    /// Why the working server cannot open a browser now.
    fn browser_unavailable(&self) -> Option<String> {
        let reconnecting = || Some(i18n::text("browser-reconnecting").into());
        let Screen::Connected(live) = &self.screen else {
            return reconnecting();
        };
        let (machine, session) = self.panel_session()?;
        if !matches!(live.link, Link::Online) {
            return reconnecting();
        }
        let Some(machine) = live.machines.list.iter().find(|m| m.id == machine) else {
            return Some(i18n::text("browser-server-unknown").into());
        };
        if !machine.connected {
            return Some(i18n::text_with(
                "common-is-offline",
                [("name", machine.name.as_str().into())],
            ));
        }
        if !machine.can_browser {
            return Some(i18n::text("browser-old-daemon").into());
        }
        if !machine.sessions.iter().any(|s| s.session_id == session) {
            return Some(i18n::text("browser-session-gone").into());
        }
        None
    }

    fn browser_agent(&self) -> &str {
        let session = match &self.screen {
            Screen::Connected(live) => (self.panel_session()).and_then(|(m, s)| live.machines.session(m, s)),
            _ => None,
        };
        session.map_or(CLAUDE, |(_, session)| session.agent())
    }

    fn browser_machine(&self) -> String {
        let (Screen::Connected(live), Some((id, _))) = (&self.screen, self.panel_session()) else {
            return String::new();
        };
        (live.machines.list.iter())
            .find(|machine| machine.id == id)
            .map(|machine| machine.name.clone())
            .unwrap_or_default()
    }

    /// The window came to be seen, or is no longer.
    pub(in crate::ui) fn browser_window_changed(&mut self, visibility: WindowVisibility, cx: &mut Context<Self>) {
        self.browser(cx)
            .update(cx, |browser, cx| browser.window_changed(visibility, cx));
    }

    /// Whether the keys go to the page of the browser beside the conversation.
    pub(in crate::ui) fn page_focused(&self, window: &Window, cx: &App) -> bool {
        self.browser_shown() && self.dock.read(cx).browser.read(cx).page_focused(window) && !self.covered(cx)
    }

    pub(in crate::ui) fn browser_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.browser_shown() && self.browser(cx).update(cx, |browser, cx| browser.escape(window, cx))
    }

    /// The field written in: the address's, or a comment's.
    pub(in crate::ui) fn browser_field<'a>(&self, cx: &'a App) -> Option<&'a Entity<TextInput>> {
        let browser = self.dock.read(cx).browser.read(cx);
        if !self.browser_shown() {
            None
        } else if browser.editing {
            Some(&browser.address)
        } else {
            let comments = &browser.comments;
            comments.bubble.is_some().then_some(&comments.field)
        }
    }

    /// Whether the keys are the panel's, asked as the window is drawn.
    pub(in crate::ui) fn browser_keeps_focus(&self, window: &Window, cx: &App) -> bool {
        let browser = self.dock.read(cx).browser.read(cx);
        let taking = browser.focus_page || browser.comments.takes_focus();
        self.browser_shown() && (taking || browser.panel.contains_focused(window, cx))
    }

    /// Asks whether to clear what the browser of `of` keeps.
    pub(super) fn ask_browser_data(&mut self, of: Of, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let name = (live.machines.session(&of.0, &of.1))
            .map(|(_, session)| gasho_gpui::state::display_name(session))
            .unwrap_or_default();
        self.open_dialog(Dialog::BrowserData(BrowserData::new(of, name)), cx);
    }

    /// 「消す」 of the dialog. The page may have gone to another session since it opened, whose browser is not the one it
    /// names: nothing is cleared then.
    pub(in crate::ui) fn clear_browser_data(&mut self, cx: &mut Context<Self>) -> Confirmed {
        let Some(Dialog::BrowserData(d)) = &self.overlay.read(cx).dialog else {
            return Confirmed::NotStarted;
        };
        if d.busy.is_some() {
            return Confirmed::NotStarted;
        }
        let view = self.browser(cx).read(cx).view_of(&d.of).map(str::to_owned);
        let request = self.request_id();
        let sent = view.is_some_and(|view| {
            self.browser_send(Request::DataClear {
                view,
                request_id: request.clone(),
            })
        });
        if !sent {
            return refused(i18n::text("browser-data-not-open"));
        }
        let asked = request.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CLEARED).await;
            this.update(cx, |this, cx| {
                this.browser_data_answered(&asked, Some(i18n::text(NO_ANSWER).into()), cx);
            })
            .ok();
        })
        .detach();
        self.awaits(Ok(request), cx)
    }

    pub(super) fn browser_data_answered(&mut self, request: &str, error: Option<String>, cx: &mut Context<Self>) {
        let answered = self.change_browser_data(cx, |d| d.answered(request, error)).flatten();
        if answered == Some(true) {
            self.overlay.as_mut(cx).dialog = None;
        }
        if answered.is_some() {
            cx.notify();
        }
    }

    /// The view the data was to be cleared by is gone.
    pub(super) fn browser_data_lost(&mut self, cx: &mut Context<Self>) {
        self.change_browser_data(cx, BrowserData::connection_lost);
    }

    fn change_browser_data<T>(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut BrowserData) -> T) -> Option<T> {
        if !matches!(self.overlay.read(cx).dialog, Some(Dialog::BrowserData(_))) {
            return None;
        }
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::BrowserData(d)) => Some(change(d)),
            _ => None,
        }
    }
}
