// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The IntegratedBrowser beside the conversation (4rtofl/Gasho.Epic#1554): the browser of the session, which runs on its
//! working server, seen and used in the side panel. Gasho Canary's alone (docs/canary.md).
//!
//! This module opens the view on it and keeps what gasho-hub tells of it; `look` draws the panel, and `page` the page
//! itself and what is done in it. Where a place of the window is in the page is told by [`Root::browser_space`] alone.
//!
//! The comments on the page's elements (4rtofl/Gasho.GPUI#817) are in `pick`, which finds the element under the mouse,
//! `comments`, which keeps and sends them, and `bubble` and `stack`, which draw them; `sent` draws those sent, in the
//! conversation. `attach` puts the page's image in the message box, and `console` shows its Console. What is seen of an
//! agent that operates the browser, and its tab taken over from it (4rtofl/Gasho.GPUI#818), is in `agent`, and where its
//! cursor is in `pointer`.

mod agent;
#[cfg(all(test, target_os = "linux"))]
mod agent_tests;
mod attach;
mod bubble;
#[cfg(all(test, target_os = "linux"))]
mod comment_tests;
mod comments;
mod console;
pub(super) mod hands;
mod look;
pub(super) mod page;
mod pick;
mod pointer;
pub(super) mod select;
pub(super) mod sent;
mod stack;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::browser::recent::{self, Keeper, Recent};
use gasho_gpui::browser::{
    self, Frame, Frames, History, Mark, MarkPlace, PageSize, PageWidth, Port, Request, State, Status, Tab, address,
};
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, HubToClient};
use gpui::{
    App, Bounds, ClipboardItem, Context, Entity, FocusHandle, Focusable, Pixels, RenderImage, ScrollHandle, Task,
    Window, WindowVisibility, prelude::*,
};
use web_time::Instant;

use super::dialogs::{BrowserData, Dialog};
use super::input::{InputEvent, Placeholder, TextInput};
use super::{Link, Root, Screen, SidePanel};
use comments::Comments;
use console::Console;
use hands::Hands;
pub(super) use look::{header_button, render, tool};
use page::PageInput;
use pick::Pick;

/// Whether the browser is for this device: not for one used by touch, an iPhone, whose screens have none
/// (4rtofl/Gasho.Epic#1554). The button is drawn by it, and [`Root::open_panel`] opens the panel by it.
pub(super) fn offered() -> bool {
    !super::touch::on()
}

/// Whose page is drawn, and used: what they do alike is told whose it is by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Host {
    Browser,
    /// The HTML in a reply, whose page has the keys ([`super::reply_html`]).
    Html,
}

/// How long the panel's size is to have stayed the same for the page to be laid out in it.
pub(super) const SETTLED: Duration = Duration::from_millis(80);
/// How long the ports and the selected text are waited for (docs/browser.md).
pub(super) const ANSWERED: Duration = Duration::from_secs(5);
/// How long the pages opened of late wait to be written: a page can change its title without end, and those that come
/// meanwhile are written at once.
const KEPT: Duration = Duration::from_secs(1);
/// How long the data is waited to be cleared.
const CLEARED: Duration = Duration::from_secs(30);
/// The text of what was asked and not answered.
pub(super) const NO_ANSWER: &str = "common-no-reply";
/// The text of a copy that is not of all that was selected.
pub(super) const COPIED_IN_PART: &str = "browser-copied-in-part";

/// A session: its working server and its id.
type Of = (String, String);

/// The menus of the bar under the tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarMenu {
    /// 「その他」.
    More,
    /// What is done with the comments.
    Comments,
}

pub(super) struct Browser {
    /// The session whose browser the view is on.
    of: Option<Of>,
    view: View,
    /// Where the page goes in the window as it was last laid out, and the scale of its screen.
    area: Option<(Bounds<Pixels>, f32)>,
    window_hidden: bool,
    width: PageWidth,
    /// The panel takes the conversation's place.
    full: bool,
    address: Entity<TextInput>,
    /// The address is being written.
    editing: bool,
    /// The id of the text that says what is wrong with it.
    address_error: Option<&'static str>,
    menu: Option<BarMenu>,
    /// When a press out of the menu closed it: on its button, the press does not open it again.
    menu_dismissed: Option<(BarMenu, Instant)>,
    menu_scroll: ScrollHandle,
    list_scroll: ScrollHandle,
    tabs_scroll: ScrollHandle,
    /// The whole panel, and the page in it.
    panel: FocusHandle,
    focus: FocusHandle,
    page: Entity<PageInput>,
    /// The page takes the keys as it is drawn next.
    focus_page: bool,
    /// The sessions left with their browser beside them: it comes back as they do.
    left: HashSet<Of>,
    /// The sessions whose agent the person took its tab over from, and has not given it back to.
    taken: HashSet<Of>,
    recent: Vec<Recent>,
    comments: Comments,
    console: Console,
    keeper: Arc<Keeper>,
    /// They are to be written in a while.
    keeping: bool,
}

/// The view on the browser.
enum View {
    /// To be opened, once there is room and the working server is there.
    Waiting,
    Opening {
        request: String,
        size: PageSize,
    },
    Open(Box<Open>),
    /// Why there is none.
    Failed(String),
}

struct Open {
    id: String,
    /// Unknown until gasho-daemon tells it.
    state: Option<State>,
    frames: Frames,
    frame: Option<Drawn>,
    decoding: Option<Task<()>>,
    /// The newest frame that came while another was decoded.
    next: Option<Frame>,
    /// The size last asked for.
    size: PageSize,
    resizing: Option<Task<()>>,
    /// Whether gasho-daemon was told that the page is seen.
    seen: bool,
    ports: Ports,
    copying: Option<Copying>,
    hands: Hands,
    caret: Option<browser::Focus>,
    /// The list of a `<select>` of the page.
    select: Option<select::Menu>,
    /// An element is being picked for a comment.
    pick: Option<Pick>,
    /// The marks each tab was last asked to have.
    marks: HashMap<String, Vec<Mark>>,
    /// The cursor of the agent that operates the browser.
    pointer: Option<agent::Pointer>,
    /// The agent as gasho-daemon last told it, and whether the person had its tab before they last pressed the button
    /// that changes that: how it is again if that is refused.
    agent_was: Option<browser::Agent>,
    taken_was: bool,
    /// A tab was asked for, and is not there yet; the address to open in it, if one was given.
    adding: bool,
    then: Option<String>,
}

/// The frame drawn.
struct Drawn {
    image: Arc<RenderImage>,
    /// The file it is of, and its type.
    file: Arc<Vec<u8>>,
    mime: String,
    seq: u64,
    css: (f32, f32),
    /// Where the elements with a mark are in it.
    marks: Vec<MarkPlace>,
    /// gasho-daemon was told that it was taken.
    taken: bool,
}

#[derive(Default)]
struct Ports {
    asked: Option<String>,
    list: Vec<Port>,
}

/// The page's selected text asked for.
struct Copying {
    request: String,
    /// It goes from the page once it is copied.
    cut: bool,
}

impl Open {
    fn new(id: String, size: PageSize) -> Self {
        Self {
            id,
            state: None,
            frames: Frames::default(),
            frame: None,
            decoding: None,
            next: None,
            size,
            resizing: None,
            seen: true,
            ports: Ports::default(),
            copying: None,
            hands: Hands::default(),
            caret: None,
            select: None,
            pick: None,
            marks: HashMap::new(),
            pointer: None,
            agent_was: None,
            taken_was: false,
            adding: false,
            then: None,
        }
    }

    fn tab(&self) -> Option<&Tab> {
        self.state.as_ref()?.shown()
    }

    /// The tab whose page is shown: neither an empty one nor one that says why it has none.
    fn page(&self) -> Option<&Tab> {
        let state = self.state.as_ref().filter(|state| state.status == Status::Ready)?;
        state.shown().filter(|tab| !tab.url.is_empty() && tab.error.is_none())
    }
}

impl Browser {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let address = cx.new(|cx| TextInput::new(false, "", Placeholder::Text("browser-address-hint"), cx).address());
        cx.subscribe(&address, |root, _, event, cx| root.browser_address_event(event, cx))
            .detach();
        let root = cx.weak_entity();
        let keeper = Arc::<Keeper>::default();
        let last = keeper.clone();
        // The app's, not the window's: the window may be gone by then, and its state with it.
        App::on_app_quit(cx, move |_| {
            write_recent(&last);
            async {}
        })
        .detach();
        Self {
            of: None,
            view: View::Waiting,
            area: None,
            window_hidden: false,
            width: PageWidth::default(),
            full: false,
            address,
            editing: false,
            address_error: None,
            menu: None,
            menu_dismissed: None,
            menu_scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
            tabs_scroll: ScrollHandle::new(),
            panel: cx.focus_handle(),
            focus: cx.focus_handle(),
            page: cx.new(|_| PageInput::new(root, Host::Browser)),
            focus_page: false,
            left: HashSet::new(),
            taken: HashSet::new(),
            recent: Vec::new(),
            comments: Comments::new(cx),
            console: Console::default(),
            keeper,
            keeping: false,
        }
    }

    /// 「即時投稿」 is as it was left.
    pub(super) fn posts_at_once(&mut self, on: bool) {
        self.comments.post_now = on;
    }

    /// How much wider the panel is with the stack of the comments than without.
    pub(super) fn beside_page(&self) -> f32 {
        if self.comments.shown { stack::WIDTH } else { 0. }
    }

    pub(super) fn is_full(&self) -> bool {
        self.full
    }

    fn open(&self) -> Option<&Open> {
        match &self.view {
            View::Open(open) => Some(open),
            _ => None,
        }
    }

    fn open_mut(&mut self) -> Option<&mut Open> {
        match &mut self.view {
            View::Open(open) => Some(open),
            _ => None,
        }
    }

    /// The view `id`, if it is the one open.
    fn view_mut(&mut self, id: &str) -> Option<&mut Open> {
        self.open_mut().filter(|open| open.id == id)
    }
}

/// The image is drawn no more: it leaves the window's atlas.
pub(super) fn release_image(image: Arc<RenderImage>, cx: &mut App) {
    cx.defer(move |cx| cx.drop_image(image, None));
}

fn release(drawn: Option<Drawn>, cx: &mut App) {
    if let Some(drawn) = drawn {
        release_image(drawn.image, cx);
    }
}

/// The image `data` is of, in base64: its file, and as it is drawn. For the background, as it takes a while.
pub(super) fn decode(mime: &str, data: &str, svg: gpui::SvgRenderer) -> Option<(gpui::Image, Arc<RenderImage>)> {
    let format = gpui::ImageFormat::from_mime_type(mime)?;
    let file = gpui::Image::from_bytes(format, decode_base64(data)?);
    let image = file.to_image_data(svg).ok()?;
    Some((file, image))
}

fn write_recent(keeper: &Keeper) {
    if let Err(error) = keeper.write() {
        eprintln!("最近開いたページを保存できませんでした: {error}");
    }
}

impl Root {
    /// Reads the pages opened of late, kept beside the settings.
    pub(super) fn read_recent_pages(&mut self) {
        if let Ok(path) = &self.path {
            self.browser.recent = recent::load(&recent::path(path));
        }
    }

    /// Writes them, off the window's thread and in a while; at once as the app quits.
    fn keep_recent_pages(&mut self, cx: &mut Context<Self>) {
        let Ok(path) = &self.path else { return };
        let keeper = self.browser.keeper.clone();
        keeper.put(recent::path(path), self.browser.recent.clone());
        if std::mem::replace(&mut self.browser.keeping, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(KEPT).await;
            this.update(cx, |this, _| this.browser.keeping = false).ok();
            cx.background_executor()
                .spawn(async move { write_recent(&keeper) })
                .await;
        })
        .detach();
    }

    pub(super) fn browser_shown(&self) -> bool {
        self.panel == SidePanel::Browser && self.panel_session().is_some()
    }

    /// The button in the session's header: it opens the browser beside the conversation, or closes it.
    pub(super) fn toggle_browser(&mut self, cx: &mut Context<Self>) {
        if self.panel == SidePanel::Browser {
            self.close_panel(cx);
        } else {
            self.open_panel(SidePanel::Browser, cx);
        }
    }

    /// The panel shows no browser any more. The browser itself goes on.
    pub(super) fn browser_left(&mut self, cx: &mut Context<Self>) {
        self.end_browser_view(cx);
        let browser = &mut self.browser;
        browser.of = None;
        browser.area = None;
        browser.full = false;
        browser.menu = None;
        browser.editing = false;
        browser.address_error = None;
        browser.width = PageWidth::default();
        browser.comments.left();
        browser.console = Console::default();
    }

    /// The session goes from the screen, and its browser with it: it comes back with the session.
    pub(super) fn browser_goes_with_session(&mut self) {
        if self.panel == SidePanel::Browser
            && let Some((machine, session)) = self.panel_session()
        {
            let of = (machine.to_owned(), session.to_owned());
            self.browser.left.insert(of);
        }
    }

    /// The session is back on the screen. Not in a narrow window, where the browser would hide it.
    pub(super) fn browser_comes_back(&mut self, cx: &mut Context<Self>) {
        let Some(of) = self.panel_session().map(|(m, s)| (m.to_owned(), s.to_owned())) else {
            return;
        };
        if self.browser.left.remove(&of) && self.panel == SidePanel::None && !self.sidebar.narrow {
            self.replacing(cx, |this, cx| this.open_panel(SidePanel::Browser, cx));
        }
    }

    /// The panel is drawn again, apart from the rest of the window's state: the conversation is not.
    fn browser_changed(&self, cx: &mut Context<Self>) {
        self.parts.browser.update(cx, |_, cx| cx.notify());
    }

    fn browser_send(&self, request: Request) -> bool {
        matches!(&self.screen, Screen::Connected(live)
            if matches!(live.link, Link::Online) && live.send(&ClientToHub::Browser(request)).is_ok())
    }

    /// Ends the view, telling gasho-daemon: the next is opened from the start.
    fn end_browser_view(&mut self, cx: &mut Context<Self>) {
        self.settle_bubble(cx);
        self.browser.console.forget();
        self.release_page(cx);
        if let View::Open(open) = std::mem::replace(&mut self.browser.view, View::Waiting) {
            self.browser_send(Request::Close { view: open.id.clone() });
            release(open.frame, cx);
        }
        self.browser_data_lost();
    }

    /// The connection to gasho-hub was lost, and the views on it with it.
    pub(super) fn browser_disconnected(&mut self, cx: &mut Context<Self>) {
        self.settle_bubble(cx);
        self.browser.console.forget();
        if let View::Open(open) = std::mem::replace(&mut self.browser.view, View::Waiting) {
            release(open.frame, cx);
        }
        self.browser_changed(cx);
    }

    /// The working server is there again, or the person asks again.
    pub(super) fn reload_browser(&mut self, cx: &mut Context<Self>) {
        if matches!(self.browser.view, View::Failed(_)) {
            self.browser.view = View::Waiting;
        }
        self.sync_browser(cx);
        self.browser_changed(cx);
    }

    /// Opens the browser anew, as it failed.
    fn restart_browser(&mut self, cx: &mut Context<Self>) {
        self.end_browser_view(cx);
        self.reload_browser(cx);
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

    /// Opens the view, once the panel is laid out and the working server is there.
    pub(super) fn sync_browser(&mut self, cx: &mut Context<Self>) {
        if self.panel != SidePanel::Browser {
            return;
        }
        let Some(of) = self.panel_session().map(|(m, s)| (m.to_owned(), s.to_owned())) else {
            return;
        };
        if self.browser.of.as_ref() != Some(&of) {
            self.end_browser_view(cx);
            self.browser.of = Some(of.clone());
        }
        if self.browser_unavailable().is_some() {
            // Why it failed is of no matter once the working server is back.
            if matches!(self.browser.view, View::Failed(_)) {
                self.browser.view = View::Waiting;
            }
            return;
        }
        if !matches!(self.browser.view, View::Waiting) {
            return;
        }
        let Some(size) = self.browser_size() else { return };
        let request = self.request_id();
        let sent = self.browser_send(Request::Open {
            request_id: request.clone(),
            machine: of.0,
            session_id: of.1,
            width: size.width,
            height: size.height,
            scale: size.scale,
        });
        if sent {
            self.browser.view = View::Opening { request, size };
            self.browser_changed(cx);
        }
    }

    /// The page to ask for, as the panel is laid out.
    fn browser_size(&self) -> Option<PageSize> {
        let (area, scale) = self.browser.area?;
        let area = (f32::from(area.size.width), f32::from(area.size.height));
        Some(PageSize::of(area, self.browser.width, scale))
    }

    /// The place the page goes in was laid out at `area`, on a screen of `scale`.
    fn browser_measured(&mut self, area: Bounds<Pixels>, scale: f32, cx: &mut Context<Self>) {
        if self.browser.area == Some((area, scale)) || !self.browser_shown() {
            return;
        }
        self.browser.area = Some((area, scale));
        let size = self.browser_size();
        let Some(open) = self.browser.open_mut() else {
            self.sync_browser(cx);
            return;
        };
        open.resizing = (size != Some(open.size)).then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SETTLED).await;
                this.update(cx, |this, _| this.resize_browser()).ok();
            })
        });
    }

    fn resize_browser(&mut self) {
        let Some(size) = self.browser_size() else { return };
        let Some(open) = self.browser.open_mut().filter(|open| open.size != size) else {
            return;
        };
        open.size = size;
        let view = open.id.clone();
        self.browser_send(Request::Resize {
            view,
            width: size.width,
            height: size.height,
            scale: size.scale,
        });
    }

    fn toggle_browser_menu(&mut self, menu: BarMenu, cx: &mut Context<Self>) {
        let just_closed = (self.browser.menu_dismissed.take())
            .is_some_and(|(closed, at)| closed == menu && at.elapsed() < Duration::from_millis(300));
        self.browser.menu = (self.browser.menu != Some(menu) && !just_closed).then_some(menu);
        self.browser_changed(cx);
    }

    fn dismiss_browser_menu(&mut self, cx: &mut Context<Self>) {
        self.browser.menu_dismissed = self.browser.menu.take().map(|menu| (menu, Instant::now()));
        self.browser_changed(cx);
    }

    /// The working server's name.
    fn browser_machine(&self) -> String {
        let Some((id, _)) = self.panel_session() else {
            return String::new();
        };
        match &self.screen {
            Screen::Connected(live) => (live.machines.list.iter())
                .find(|machine| machine.id == id)
                .map(|machine| machine.name.clone())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// The titles and the addresses of the pages opened of late on the working server.
    fn recent_pages(&self) -> Vec<(String, String)> {
        let Some((machine, _)) = self.panel_session() else {
            return Vec::new();
        };
        (self.browser.recent.iter())
            .filter(|recent| recent.machine == machine)
            .map(|recent| (recent.title.clone(), recent.url.clone()))
            .collect()
    }

    fn pick_page_width(&mut self, width: PageWidth, cx: &mut Context<Self>) {
        self.browser.menu = None;
        self.browser.width = width;
        self.resize_browser();
        self.browser_changed(cx);
    }

    fn toggle_browser_full(&mut self, cx: &mut Context<Self>) {
        self.browser.full = !self.browser.full;
        cx.notify();
    }

    /// The window came to be seen, or is no longer.
    pub(super) fn browser_window_changed(&mut self, visibility: WindowVisibility, cx: &mut Context<Self>) {
        self.browser.window_hidden = !visibility.is_visible();
        self.sync_browser_seen();
        if !self.browser.window_hidden {
            self.browser_changed(cx);
        }
    }

    /// Tells gasho-daemon whether the page is seen, where that changed: it sends no frame of one that is not.
    fn sync_browser_seen(&mut self) {
        let seen = !self.browser.window_hidden && self.detail_ref().is_none_or(|detail| !detail.viewing());
        let Some(open) = self.browser.open_mut().filter(|open| open.seen != seen) else {
            return;
        };
        open.seen = seen;
        let view = open.id.clone();
        self.browser_send(Request::Show { view, shown: seen });
        if !seen {
            // It is not drawn, which would tell so.
            self.browser_frame_drawn();
        }
    }

    pub(super) fn browser_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        match message {
            HubToClient::BrowserOpened(opened) => self.browser_opened(opened, cx),
            HubToClient::BrowserState(state) => self.browser_state(state, cx),
            HubToClient::BrowserFrame(frame) => self.browser_frame(frame, cx),
            HubToClient::BrowserFocus(focus) => {
                let Some(open) = self.browser.view_mut(&focus.view) else {
                    return;
                };
                open.caret = Some(focus);
                self.browser_changed(cx);
            }
            HubToClient::BrowserCursor(cursor) => self.browser_cursor(cursor, cx),
            HubToClient::BrowserSelect(select) => self.browser_select(select, cx),
            HubToClient::BrowserClosed(closed) => {
                if self.browser.view_mut(&closed.view).is_none() {
                    return;
                }
                if let View::Open(open) = std::mem::replace(&mut self.browser.view, View::Failed(closed.error)) {
                    release(open.frame, cx);
                }
                self.browser_data_lost();
                self.browser.console.forget();
                self.settle_bubble(cx);
                cx.notify();
            }
            HubToClient::BrowserElement(found) => self.element_found(found, cx),
            HubToClient::BrowserConsole(read) => self.console_read(read, cx),
            HubToClient::BrowserRefused(refused) => self.browser_refused(refused, cx),
            HubToClient::BrowserSelection(selection) => self.browser_selection(selection, cx),
            HubToClient::BrowserPorts(ports) => {
                let Some(open) = self.browser.view_mut(&ports.view) else {
                    return;
                };
                if open.ports.asked.take_if(|asked| *asked == ports.request_id).is_some() {
                    open.ports.list = ports.ports;
                    self.browser_changed(cx);
                }
            }
            HubToClient::BrowserDataCleared(cleared) => {
                self.browser_data_answered(&cleared.request_id, cleared.error, cx);
            }
            _ => {}
        }
    }

    fn browser_opened(&mut self, opened: browser::Opened, cx: &mut Context<Self>) {
        let size = match &self.browser.view {
            View::Opening { request, size } if *request == opened.request_id => *size,
            _ => {
                // The panel closed as it was opened: only now has the view an id to be closed by.
                if let Some(view) = opened.view {
                    self.browser_send(Request::Close { view });
                }
                return;
            }
        };
        self.browser.view = match opened.view {
            Some(view) => View::Open(Box::new(Open::new(view, size))),
            None => View::Failed(opened.error.unwrap_or_else(|| i18n::text(NO_ANSWER).into())),
        };
        // The panel's size, or whether it is seen, may have changed as it was opened.
        self.resize_browser();
        self.sync_browser_seen();
        self.browser_changed(cx);
    }

    fn browser_state(&mut self, state: State, cx: &mut Context<Self>) {
        let Some(open) = self.browser.view_mut(&state.view) else {
            return;
        };
        let before = open.state.as_ref().and_then(|state| state.tab.clone());
        let moved = before != state.tab;
        let first = open.state.is_none();
        let mut dropped = None;
        let mut frame = None;
        if moved {
            frame = open.frame.take();
            dropped = open.next.take().map(|frame| frame.seq);
            open.hands.elsewhere();
            open.caret = None;
            open.select = None;
            open.pick = None;
        }
        let then = if moved && !first {
            open.adding = false;
            open.then.take()
        } else {
            None
        };
        let empty = (state.shown()).is_none_or(|tab| tab.url.is_empty());
        let asks = empty && (moved || first);
        let opened = state
            .shown()
            .filter(|tab| !tab.loading && tab.error.is_none())
            .map(|tab| (tab.url.clone(), tab.title.clone()));
        let writes = !first && moved && empty;
        open.state = Some(state);
        let has_page = open.page().is_some();
        if !has_page {
            open.pick = None;
        }
        release(frame, cx);
        if moved || !has_page {
            self.settle_bubble(cx);
        }
        if let Some(seq) = dropped {
            self.browser_took(seq);
        }
        if let Some(url) = then {
            self.browser_go(url, cx);
        } else if moved && !writes {
            self.browser.editing = false;
        }
        if asks {
            self.ask_ports(cx);
        }
        let remembered = match (opened, &self.browser.of) {
            (Some((url, title)), Some((machine, _))) => {
                recent::remember(&mut self.browser.recent, machine, &url, &title)
            }
            _ => false,
        };
        if remembered {
            self.keep_recent_pages(cx);
        }
        self.agent_told(first, cx);
        self.comment_s_page_came(cx);
        self.sync_marks();
        self.sync_console(cx);
        self.browser_changed(cx);
    }

    /// Tells gasho-daemon that the frames up to `seq` were taken, or passed over.
    fn browser_took(&self, seq: u64) {
        if let Some(open) = self.browser.open() {
            self.browser_send(Request::FrameAck {
                view: open.id.clone(),
                seq,
            });
        }
    }

    fn browser_frame(&mut self, frame: Frame, cx: &mut Context<Self>) {
        let Some(open) = self.browser.view_mut(&frame.view) else {
            return;
        };
        let shown = open.state.as_ref().and_then(|state| state.tab.as_deref());
        if !open.frames.take(frame.seq, &frame.tab, shown) {
            self.browser_took(frame.seq);
        } else if open.decoding.is_some() {
            // The one it takes the place of is told taken with it.
            open.next = Some(frame);
        } else {
            self.decode_frame(frame, cx);
        }
    }

    /// Decodes the frame off the window's thread, one at a time.
    fn decode_frame(&mut self, frame: Frame, cx: &mut Context<Self>) {
        let svg = cx.svg_renderer();
        let Some(open) = self.browser.open_mut() else { return };
        let (view, tab, seq) = (frame.view.clone(), frame.tab.clone(), frame.seq);
        let work = cx.background_executor().spawn(async move {
            let (file, image) = decode(&frame.mime, &frame.data, svg)?;
            Some(Drawn {
                image,
                file: Arc::new(file.bytes),
                mime: frame.mime,
                seq,
                css: (frame.css_width, frame.css_height),
                marks: frame.marks,
                taken: false,
            })
        });
        open.decoding = Some(cx.spawn(async move |this, cx| {
            let drawn = work.await;
            this.update(cx, |this, cx| {
                if this.browser.view_mut(&view).is_some() {
                    this.frame_decoded(&tab, seq, drawn, cx);
                }
            })
            .ok();
        }));
    }

    fn frame_decoded(&mut self, tab: &str, seq: u64, drawn: Option<Drawn>, cx: &mut Context<Self>) {
        let Some(open) = self.browser.open_mut() else { return };
        open.decoding = None;
        let next = open.next.take();
        let shown = open.state.as_ref().and_then(|state| state.tab.as_deref()) == Some(tab);
        match drawn.filter(|_| shown) {
            Some(drawn) => {
                let before = open.frame.replace(drawn);
                let seen = open.seen;
                release(before, cx);
                if !seen {
                    self.browser_frame_drawn();
                }
                self.follow_comment_bubble();
                self.pick_in_frame(cx);
                self.browser_changed(cx);
            }
            None => self.browser_took(seq),
        }
        if let Some(next) = next {
            self.decode_frame(next, cx);
        }
    }

    /// The frame is on the screen: gasho-daemon may send another.
    fn browser_frame_drawn(&mut self) {
        let Some(open) = self.browser.open_mut() else { return };
        if let Some(drawn) = open.frame.as_mut().filter(|drawn| !drawn.taken) {
            drawn.taken = true;
            let seq = drawn.seq;
            self.browser_took(seq);
        }
    }

    fn browser_refused(&mut self, refused: browser::Refused, cx: &mut Context<Self>) {
        if let Some(view) = &refused.view
            && self.browser.view_mut(view).is_none()
        {
            return;
        }
        match refused.message.as_str() {
            "browser.data.clear" => {
                let request = refused.request_id.unwrap_or_default();
                self.browser_data_answered(&request, Some(refused.error), cx);
            }
            "browser.navigate"
            | "browser.tab.add"
            | "browser.tab.close"
            | "browser.tab.select"
            | "browser.history"
            | "browser.install"
            | "browser.selection.get"
            | "browser.select.choose" => {
                if let Some(open) = self.browser.open_mut() {
                    open.adding = false;
                    open.then = None;
                    open.copying = None;
                }
                self.notice = Some(refused.error.into());
                cx.notify();
            }
            "browser.control" => {
                self.control_refused(cx);
                self.notice = Some(refused.error.into());
                cx.notify();
            }
            "browser.element.get" => self.element_refused(&refused.request_id.unwrap_or_default(), refused.error, cx),
            "browser.console.get" => self.console_refused(&refused.request_id.unwrap_or_default(), refused.error, cx),
            // The rest is not what the person asked for by itself: what comes of it shows in the page.
            _ => {}
        }
    }

    /// Asks which ports are listened on, for the lists of pages to open.
    fn ask_ports(&mut self, cx: &mut Context<Self>) {
        let request = self.request_id();
        let Some(open) = self.browser.open_mut().filter(|open| open.ports.asked.is_none()) else {
            return;
        };
        open.ports.asked = Some(request.clone());
        let view = open.id.clone();
        self.browser_send(Request::PortsGet {
            view,
            request_id: request.clone(),
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, _| {
                if let Some(open) = this.browser.open_mut() {
                    open.ports.asked.take_if(|asked| *asked == request);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Asks for the text selected in the page, which goes into the clipboard; `cut`, it goes from the page then.
    fn copy_page_selection(&mut self, cut: bool, cx: &mut Context<Self>) {
        let request = self.request_id();
        let Some(open) = self.browser.open_mut() else { return };
        let Some(tab) = open.page().map(|tab| tab.id.clone()) else {
            return;
        };
        open.copying = Some(Copying {
            request: request.clone(),
            cut,
        });
        let view = open.id.clone();
        self.browser_send(Request::SelectionGet {
            view,
            request_id: request.clone(),
            tab,
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, cx| {
                let late = (this.browser.open_mut())
                    .and_then(|open| open.copying.take_if(|copying| copying.request == request))
                    .is_some();
                if late {
                    this.notice =
                        Some(i18n::text_with("browser-not-copied", [("error", i18n::text(NO_ANSWER).into())]).into());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn browser_selection(&mut self, selection: browser::Selection, cx: &mut Context<Self>) {
        let Some(open) = self.browser.view_mut(&selection.view) else {
            return;
        };
        let Some(copying) = open.copying.take_if(|copying| copying.request == selection.request_id) else {
            return;
        };
        if let Some(error) = selection.error {
            self.notice = Some(error.into());
            cx.notify();
            return;
        }
        if selection.text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(selection.text));
        if selection.truncated {
            self.notice = Some(i18n::text(COPIED_IN_PART).into());
            cx.notify();
        } else if copying.cut {
            self.delete_page_selection(cx);
        }
    }

    /// Opens a tab, whose address is to be written, or that opens `url`.
    fn add_browser_tab(&mut self, url: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.release_page(cx);
        let writes = url.is_none();
        let Some(open) = self.browser.open_mut() else { return };
        open.adding = writes;
        let view = open.id.clone();
        self.browser_send(Request::TabAdd { view, url });
        if writes {
            self.write_address("", window, cx);
        }
    }

    fn select_browser_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        self.browser.comments.goes_elsewhere();
        self.release_page(cx);
        if let Some(view) = self.browser.open().map(|open| open.id.clone()) {
            self.browser_send(Request::TabSelect { view, tab });
        }
    }

    /// Closes the tab, and the panel with the last.
    fn close_browser_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        let Some(open) = self.browser.open().filter(|open| !open.acts_in(&tab)) else {
            return;
        };
        let last = open.state.as_ref().is_some_and(|state| state.tabs.len() == 1);
        let view = open.id.clone();
        self.browser_send(Request::TabClose { view, tab });
        if last {
            self.close_panel(cx);
        }
    }

    fn browser_history(&mut self, action: History) {
        let Some(open) = self.browser.open().filter(|open| !open.acts()) else {
            return;
        };
        let Some(tab) = open.tab().filter(|tab| !tab.url.is_empty()) else {
            return;
        };
        self.browser_send(Request::History {
            view: open.id.clone(),
            tab: tab.id.clone(),
            action,
        });
    }

    fn install_browser(&mut self) {
        if let Some(view) = self.browser.open().map(|open| open.id.clone()) {
            self.browser_send(Request::Install { view });
        }
    }

    /// Opens `url` in the tab shown; in the one asked for, once it is there.
    fn browser_go(&mut self, url: String, cx: &mut Context<Self>) {
        if (self.browser.open()).is_some_and(|open| open.acts() && !open.adding) {
            return;
        }
        self.browser.comments.goes_elsewhere();
        self.browser.editing = false;
        self.browser.address_error = None;
        self.browser.focus_page = true;
        let Some(open) = self.browser.open_mut() else { return };
        if open.adding {
            open.then = Some(url);
        } else {
            let view = open.id.clone();
            let request = match open.tab() {
                Some(tab) => Request::Navigate {
                    view,
                    tab: tab.id.clone(),
                    url,
                },
                None => Request::TabAdd { view, url: Some(url) },
            };
            self.browser_send(request);
        }
        self.browser_changed(cx);
    }

    /// The address is written, from `text`, all of it selected.
    fn write_address(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.browser.editing = true;
        self.browser.menu = None;
        self.browser.address_error = None;
        self.browser.address.update(cx, |address, cx| {
            address.set_text(text, cx);
            address.select_all(cx);
        });
        window.focus(&self.browser.address.focus_handle(cx), cx);
        self.ask_ports(cx);
        self.browser_changed(cx);
    }

    fn browser_address_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Submit => {
                let typed = self.browser.address.read(cx).text().to_owned();
                match address::read(&typed) {
                    Ok(url) => self.browser_go(url, cx),
                    Err(error) => self.browser.address_error = Some(error),
                }
            }
            InputEvent::Edited => self.browser.address_error = None,
            _ => {}
        }
        // Leaving the field ends the writing, as the panel is drawn ([`Self::sync_browser_focus`]).
        self.browser_changed(cx);
    }

    /// Esc in the panel closes what is open over it, then stops writing the address, then the comment, then the picking
    /// of an element; whether it did.
    pub(super) fn browser_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.browser_shown() {
            return false;
        }
        if self.browser.menu.is_some() {
            self.browser.menu = None;
        } else if self.browser.editing {
            self.browser.editing = false;
            self.browser.address_error = None;
            window.focus(&self.browser.focus, cx);
        } else if self.browser.comments.bubble.is_some() {
            self.close_comment_bubble(cx);
        } else if self.picking() {
            self.end_picking(cx);
        } else {
            return false;
        }
        self.browser_changed(cx);
        true
    }

    /// The field written in: the address's, or a comment's.
    pub(super) fn browser_field(&self) -> Option<&Entity<TextInput>> {
        if !self.browser_shown() {
            None
        } else if self.browser.editing {
            Some(&self.browser.address)
        } else {
            let comments = &self.browser.comments;
            comments.bubble.is_some().then_some(&comments.field)
        }
    }

    /// Whether the keys are the panel's, asked as the window is drawn.
    pub(super) fn browser_keeps_focus(&self, window: &Window, cx: &App) -> bool {
        let browser = &self.browser;
        let taking = browser.focus_page || browser.comments.takes_focus();
        self.browser_shown() && (taking || browser.panel.contains_focused(window, cx))
    }

    /// As the panel is drawn: the page takes the keys it was to take, and the address is written only in its field.
    fn sync_browser_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.browser.focus_page) {
            window.focus(&self.browser.focus, cx);
        }
        self.sync_comment_field(window, cx);
        if self.page_select_open() && !self.browser.focus.is_focused(window) {
            self.answer_select(false);
        }
        if self.browser.editing && !self.browser.address.focus_handle(cx).is_focused(window) {
            self.browser.editing = false;
            self.browser.address_error = None;
        }
    }

    fn ask_browser_data(&mut self, cx: &mut Context<Self>) {
        self.browser.menu = None;
        let name = match (&self.screen, &self.browser.of) {
            (Screen::Connected(live), Some((machine, session))) => live
                .machines
                .session(machine, session)
                .map(|(_, session)| gasho_gpui::state::display_name(session)),
            _ => None,
        };
        self.open_dialog(Dialog::BrowserData(BrowserData::new(name.unwrap_or_default())), cx);
        self.browser_changed(cx);
    }

    /// 「消す」 of the dialog.
    pub(super) fn clear_browser_data(&mut self, cx: &mut Context<Self>) {
        let request = self.request_id();
        let sent = match self.browser.open().map(|open| open.id.clone()) {
            Some(view) => self.browser_send(Request::DataClear {
                view,
                request_id: request.clone(),
            }),
            None => false,
        };
        if let Some(Dialog::BrowserData(d)) = self.live_mut().and_then(|live| live.dialog.as_mut()) {
            d.asked(sent.then(|| request.clone()));
        }
        cx.notify();
        if sent {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(CLEARED).await;
                this.update(cx, |this, cx| {
                    this.browser_data_answered(&request, Some(i18n::text(NO_ANSWER).into()), cx);
                })
                .ok();
            })
            .detach();
        }
    }

    fn browser_data_answered(&mut self, request: &str, error: Option<String>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        if let Some(Dialog::BrowserData(d)) = &mut live.dialog
            && let Some(done) = d.answered(request, error)
        {
            if done {
                live.dialog = None;
            }
            cx.notify();
        }
    }

    /// The view the data was to be cleared by is gone.
    fn browser_data_lost(&mut self) {
        if let Some(Dialog::BrowserData(d)) = self.live_mut().and_then(|live| live.dialog.as_mut()) {
            d.connection_lost();
        }
    }
}
