// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The IntegratedBrowser beside the conversation (4rtofl/Gasho.Epic#1554): the browser of the session, which runs on its
//! working server, seen and used in the side panel. Gasho Canary's alone (docs/canary.md).
//!
//! It is a view of its own in the panel ([`super::dock_panel::DockView`]), as a terminal is ([`super::terminal::Panel`]):
//! what comes of the page draws it, and neither the conversation nor the sidebar. This module keeps what gasho-hub tells
//! of it; `host` is what [`Root`] does for it, `look` draws the panel, and `page` the page itself and what is done in it.
//! Where a place of the window is in the page is told by [`Browser::space`] alone.
//!
//! The comments on the page's elements (4rtofl/Gasho.GPUI#817) are in `pick`, which finds the element under the mouse,
//! `comments`, which keeps them, and `bubble` and `stack`, which draw them; `post` is what [`Root`] does for them, and
//! `sent` draws those sent, in the conversation. `attach` puts the page's image in the message box, and `console` shows
//! its Console. What is seen of an agent that operates the browser, and its tab taken over from it
//! (4rtofl/Gasho.GPUI#818), is in `agent`, and where its cursor is in `pointer`.
//!
//! [`Root`] calls it, and it asks [`Root`] for what is the window's (to send, to close the panel, to say something) by
//! [`Browser::ask`] alone: once what goes on now is done, in the order asked.

mod agent;
#[cfg(all(test, target_os = "linux"))]
mod agent_tests;
mod attach;
mod bubble;
#[cfg(all(test, target_os = "linux"))]
mod comment_tests;
mod comments;
mod console;
mod host;
mod look;
mod page;
mod pick;
mod pointer;
mod post;
mod select;
pub(super) mod sent;
mod stack;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::browser::input::{Button, Pace};
use gasho_gpui::browser::recent::{self, Keeper, Recent};
use gasho_gpui::browser::{
    self, Frame, Frames, History, Mark, MarkPlace, PageSize, PageWidth, Port, Request, State, Status, Tab, address,
};
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::state::HubToClient;
use gpui::{
    App, Bounds, ClipboardItem, Context, Empty, Entity, FocusHandle, Focusable, Pixels, Render, RenderImage,
    ScrollHandle, SharedString, Task, WeakEntity, Window, WindowVisibility, prelude::*,
};
use web_time::Instant;

use super::Root;
use super::input::{InputEvent, Placeholder, TextInput};
use comments::Comments;
use console::Console;
use host::Around;
use pick::Pick;

pub(super) use agent::{at_work, header_mark};

/// Whether the browser is for this device: not for one used by touch, an iPhone or Android, whose screens have none
/// (4rtofl/Gasho.Epic#1554). The button is drawn by it, and [`Root::open_panel`] opens the panel by it.
pub(super) fn offered() -> bool {
    !super::touch::on()
}

/// How long the panel's size is to have stayed the same for the page to be laid out in it.
const SETTLED: Duration = Duration::from_millis(80);
/// How long the ports and the selected text are waited for (docs/browser.md).
const ANSWERED: Duration = Duration::from_secs(5);
/// How long the pages opened of late wait to be written: a page can change its title without end, and those that come
/// meanwhile are written at once.
const KEPT: Duration = Duration::from_secs(1);
/// The text of what was asked and not answered.
const NO_ANSWER: &str = "common-no-reply";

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
    root: WeakEntity<Root>,
    /// The session whose browser the view is on.
    of: Option<Of>,
    view: View,
    /// Where the page goes in the window as it was last laid out, and the scale of its screen.
    area: Option<(Bounds<Pixels>, f32)>,
    window_hidden: bool,
    /// An image or a file is open over the whole window, as it was drawn last.
    under_viewer: bool,
    /// The working server could not open a browser, as it was drawn last.
    unavailable: bool,
    /// The whole panel's width as it was drawn last, with what it has beside the page.
    panel_width: f32,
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
    /// Where the page's cursor was drawn last, by which the IME opens its window.
    caret: Option<Bounds<Pixels>>,
    /// The page takes the keys as it is drawn next.
    focus_page: bool,
    /// The sessions left with their browser beside them: it comes back as they do.
    left_open: HashSet<Of>,
    /// The sessions whose agent the person took its tab over from, and has not given it back to.
    taken: HashSet<Of>,
    comments: Comments,
    console: Console,
    recent: Vec<Recent>,
    /// The file they are kept in.
    recent_at: Option<PathBuf>,
    keeper: Arc<Keeper>,
    /// They are to be written in a while.
    keeping: bool,
    next_request: u64,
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
    pace: Pace,
    pacing: Option<Task<()>>,
    /// What an IME composes in the page, and what it selects of it, in UTF-16 units.
    composing: Option<(String, Range<usize>)>,
    caret: Option<browser::Focus>,
    /// The list of a `<select>` of the page.
    select: Option<select::Menu>,
    /// An element is being picked for a comment.
    pick: Option<Pick>,
    /// The marks each tab was last asked to have.
    marks: HashMap<String, Vec<Mark>>,
    /// The keys held in the page, by gpui's name.
    held: Vec<String>,
    /// The button held in the page, and where it was last.
    pressed: Option<(Button, (f32, f32))>,
    /// The mouse is over the page.
    over: bool,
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
    tab: String,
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
            pace: Pace::default(),
            pacing: None,
            composing: None,
            caret: None,
            select: None,
            pick: None,
            marks: HashMap::new(),
            held: Vec::new(),
            pressed: None,
            over: false,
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
    pub(super) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        let address = cx.new(|cx| TextInput::new(false, "", Placeholder::Text("browser-address-hint"), cx).address());
        cx.subscribe(&address, |browser, _, event, cx| browser.address_event(event, cx))
            .detach();
        let keeper = Arc::<Keeper>::default();
        let last = keeper.clone();
        // The app's, not the window's: the window may be gone by then, and its state with it.
        App::on_app_quit(cx, move |_| {
            write_recent(&last);
            async {}
        })
        .detach();
        Self {
            root,
            of: None,
            view: View::Waiting,
            area: None,
            window_hidden: false,
            under_viewer: false,
            unavailable: false,
            panel_width: 0.,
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
            caret: None,
            focus_page: false,
            left_open: HashSet::new(),
            taken: HashSet::new(),
            comments: Comments::new(cx),
            console: Console::default(),
            recent: Vec::new(),
            recent_at: None,
            keeper,
            keeping: false,
            next_request: 0,
        }
    }

    /// Has `act` done by [`Root`] once what goes on now is done, in the order asked: it may be [`Root`] that calls.
    fn ask(&self, cx: &mut App, act: impl FnOnce(&mut Root, &mut Context<Root>) + 'static) {
        let root = self.root.clone();
        cx.defer(move |cx| {
            root.update(cx, act).ok();
        });
    }

    fn send(&self, request: Request, cx: &mut App) {
        self.ask(cx, move |root, _| {
            root.browser_send(request);
        });
    }

    /// Says `text` over the window.
    fn say(&self, text: SharedString, cx: &mut App) {
        self.ask(cx, move |root, cx| {
            root.notice = Some(text);
            cx.notify();
        });
    }

    fn request_id(&mut self) -> String {
        self.next_request += 1;
        format!("browser-{}", self.next_request)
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

    /// The view open on the browser of `of`; none, where the one open is another session's.
    fn view_of(&self, of: &Of) -> Option<&str> {
        (self.open().filter(|_| self.of.as_ref() == Some(of))).map(|open| open.id.as_str())
    }

    /// The view `id`, if it is the one open.
    fn view_mut(&mut self, id: &str) -> Option<&mut Open> {
        self.open_mut().filter(|open| open.id == id)
    }
}

/// The image is drawn no more: it leaves the window's atlas.
fn release(drawn: Option<Drawn>, cx: &mut App) {
    if let Some(drawn) = drawn {
        cx.defer(move |cx| cx.drop_image(drawn.image, None));
    }
}

fn write_recent(keeper: &Keeper) {
    if let Err(error) = keeper.write() {
        eprintln!("最近開いたページを保存できませんでした: {error}");
    }
}

impl Render for Browser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::parts::drawn::count(cx.entity_id());
        let Some(around) = self.root.upgrade().map(|root| Around::of(root.read(cx), self)) else {
            return Empty.into_any_element();
        };
        self.under_viewer = around.viewing;
        self.unavailable = around.unavailable.is_some();
        self.panel_width = around.width;
        self.comments.sends_by_ctrl_enter(around.ctrl_enter_send, cx);
        self.sync_seen(cx);
        self.sync_focus(window, cx);
        look::render(self, &around, window, cx)
    }
}

/// The pages opened of late.
impl Browser {
    /// Reads them, kept beside the settings at `config`.
    pub(super) fn read_recent(&mut self, config: &Path) {
        let path = recent::path(config);
        self.recent = recent::load(&path);
        self.recent_at = Some(path);
    }

    /// Writes them, off the window's thread and in a while; at once as the app quits.
    fn keep_recent(&mut self, cx: &mut Context<Self>) {
        let Some(path) = &self.recent_at else { return };
        let keeper = self.keeper.clone();
        keeper.put(path.clone(), self.recent.clone());
        if std::mem::replace(&mut self.keeping, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(KEPT).await;
            this.update(cx, |this, _| this.keeping = false).ok();
            cx.background_executor()
                .spawn(async move { write_recent(&keeper) })
                .await;
        })
        .detach();
    }

    /// The titles and the addresses of those opened on the working server.
    fn recent_pages(&self) -> Vec<(String, String)> {
        let Some((machine, _)) = &self.of else {
            return Vec::new();
        };
        (self.recent.iter())
            .filter(|recent| recent.machine == *machine)
            .map(|recent| (recent.title.clone(), recent.url.clone()))
            .collect()
    }
}

/// The view on the browser, and what gasho-hub tells of it.
impl Browser {
    /// The panel shows the browser of `of`, whose working server is there if `available`: the view is opened, once the
    /// panel is laid out.
    fn follow(&mut self, of: Of, available: bool, cx: &mut Context<Self>) {
        if self.of.as_ref() != Some(&of) {
            self.end_view(cx);
            self.of = Some(of.clone());
        }
        if !available {
            // Why it failed is of no matter once the working server is back.
            if matches!(self.view, View::Failed(_)) {
                self.view = View::Waiting;
            }
            return;
        }
        if !matches!(self.view, View::Waiting) {
            return;
        }
        let Some(size) = self.size() else { return };
        let request = self.request_id();
        self.view = View::Opening {
            request: request.clone(),
            size,
        };
        self.ask(cx, move |root, cx| {
            let sent = root.browser_send(Request::Open {
                request_id: request.clone(),
                machine: of.0,
                session_id: of.1,
                width: size.width,
                height: size.height,
                scale: size.scale,
            });
            if !sent {
                root.browser(cx)
                    .update(cx, |browser, cx| browser.not_sent(&request, cx));
            }
        });
        cx.notify();
    }

    /// `request`, to open the view, did not go: it waits to be opened again.
    fn not_sent(&mut self, request: &str, cx: &mut Context<Self>) {
        if matches!(&self.view, View::Opening { request: asked, .. } if asked == request) {
            self.view = View::Waiting;
            cx.notify();
        }
    }

    /// Ends the view, telling gasho-daemon: the next is opened from the start.
    fn end_view(&mut self, cx: &mut Context<Self>) {
        self.settle_bubble(cx);
        self.console.forget();
        self.release_page(cx);
        if let View::Open(open) = std::mem::replace(&mut self.view, View::Waiting) {
            self.send(Request::Close { view: open.id.clone() }, cx);
            release(open.frame, cx);
        }
        self.ask(cx, |root, cx| root.browser_data_lost(cx));
    }

    /// The panel shows no browser any more. The browser itself goes on.
    fn left(&mut self, cx: &mut Context<Self>) {
        self.end_view(cx);
        self.of = None;
        self.area = None;
        self.menu = None;
        self.editing = false;
        self.address_error = None;
        self.focus_page = false;
        self.width = PageWidth::default();
        self.full = false;
        self.comments.left();
        self.console = Console::default();
    }

    /// Who was signed in no longer is: nothing of their pages stays, but those opened of late, which are kept with the
    /// device's settings, and the comments on them, which go with the rest that is written ([`Root::forget_written`]).
    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.left(cx);
        self.left_open.clear();
        self.taken.clear();
        self.address.update(cx, |address, cx| address.set_text("", cx));
        cx.notify();
    }

    /// The connection to gasho-hub was lost, and the view on it with it.
    fn disconnected(&mut self, cx: &mut Context<Self>) {
        self.settle_bubble(cx);
        self.console.forget();
        if let View::Open(open) = std::mem::replace(&mut self.view, View::Waiting) {
            release(open.frame, cx);
        }
        cx.notify();
    }

    /// Opens the browser anew, as it failed.
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.end_view(cx);
        self.ask(cx, |root, cx| root.sync_browser(cx));
        cx.notify();
    }

    /// The page to ask for, as the panel is laid out.
    fn size(&self) -> Option<PageSize> {
        let (area, scale) = self.area?;
        let area = (f32::from(area.size.width), f32::from(area.size.height));
        Some(PageSize::of(area, self.width, scale))
    }

    /// The place the page goes in was laid out at `area`, on a screen of `scale`.
    fn measured(&mut self, area: Bounds<Pixels>, scale: f32, cx: &mut Context<Self>) {
        if self.area == Some((area, scale)) || self.of.is_none() {
            return;
        }
        self.area = Some((area, scale));
        let size = self.size();
        let Some(open) = self.open_mut() else {
            self.ask(cx, |root, cx| root.sync_browser(cx));
            return;
        };
        open.resizing = (size != Some(open.size)).then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SETTLED).await;
                this.update(cx, |this, cx| this.resize(cx)).ok();
            })
        });
    }

    fn resize(&mut self, cx: &mut Context<Self>) {
        let Some(size) = self.size() else { return };
        let Some(open) = self.open_mut().filter(|open| open.size != size) else {
            return;
        };
        open.size = size;
        let view = open.id.clone();
        let resize = Request::Resize {
            view,
            width: size.width,
            height: size.height,
            scale: size.scale,
        };
        self.send(resize, cx);
    }

    /// The window came to be seen, or is no longer.
    fn window_changed(&mut self, visibility: WindowVisibility, cx: &mut Context<Self>) {
        self.window_hidden = !visibility.is_visible();
        self.sync_seen(cx);
        if !self.window_hidden {
            cx.notify();
        }
    }

    /// Tells gasho-daemon whether the page is seen, where that changed: it sends no frame of one that is not.
    fn sync_seen(&mut self, cx: &mut Context<Self>) {
        let seen = !self.window_hidden && !self.under_viewer;
        let Some(open) = self.open_mut().filter(|open| open.seen != seen) else {
            return;
        };
        open.seen = seen;
        let view = open.id.clone();
        self.send(Request::Show { view, shown: seen }, cx);
        if !seen {
            // It is not drawn, which would tell so.
            self.frame_drawn(cx);
        }
    }

    fn message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        match message {
            HubToClient::BrowserOpened(opened) => self.opened(opened, cx),
            HubToClient::BrowserState(state) => self.state(state, cx),
            HubToClient::BrowserFrame(frame) => self.frame(frame, cx),
            HubToClient::BrowserFocus(focus) => {
                let Some(open) = self.view_mut(&focus.view) else {
                    return;
                };
                open.caret = Some(focus);
                cx.notify();
            }
            HubToClient::BrowserCursor(cursor) => self.agent_points(cursor, cx),
            HubToClient::BrowserSelect(select) => self.select(select, cx),
            HubToClient::BrowserClosed(closed) => {
                if self.view_mut(&closed.view).is_none() {
                    return;
                }
                if let View::Open(open) = std::mem::replace(&mut self.view, View::Failed(closed.error)) {
                    release(open.frame, cx);
                }
                self.ask(cx, |root, cx| root.browser_data_lost(cx));
                self.console.forget();
                self.settle_bubble(cx);
                cx.notify();
            }
            HubToClient::BrowserElement(found) => self.element_found(found, cx),
            HubToClient::BrowserConsole(read) => self.console_read(read, cx),
            HubToClient::BrowserRefused(refused) => self.refused(refused, cx),
            HubToClient::BrowserSelection(selection) => self.selection(selection, cx),
            HubToClient::BrowserPorts(ports) => {
                let Some(open) = self.view_mut(&ports.view) else {
                    return;
                };
                if open.ports.asked.take_if(|asked| *asked == ports.request_id).is_some() {
                    open.ports.list = ports.ports;
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    fn opened(&mut self, opened: browser::Opened, cx: &mut Context<Self>) {
        let size = match &self.view {
            View::Opening { request, size } if *request == opened.request_id => *size,
            _ => {
                // The panel closed as it was opened: only now has the view an id to be closed by.
                if let Some(view) = opened.view {
                    self.send(Request::Close { view }, cx);
                }
                return;
            }
        };
        self.view = match opened.view {
            Some(view) => View::Open(Box::new(Open::new(view, size))),
            None => View::Failed(opened.error.unwrap_or_else(|| i18n::text(NO_ANSWER).into())),
        };
        // The panel's size, or whether it is seen, may have changed as it was opened.
        self.resize(cx);
        self.sync_seen(cx);
        cx.notify();
    }

    fn state(&mut self, state: State, cx: &mut Context<Self>) {
        let Some(open) = self.view_mut(&state.view) else {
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
            open.composing = None;
            open.caret = None;
            open.select = None;
            open.pick = None;
            open.held.clear();
            open.pressed = None;
            open.pace = Pace::default();
            open.pacing = None;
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
            self.took(seq, cx);
        }
        if let Some(url) = then {
            self.go(url, cx);
        } else if moved && !writes {
            self.editing = false;
        }
        if asks {
            self.ask_ports(cx);
        }
        let remembered = match (opened, &self.of) {
            (Some((url, title)), Some((machine, _))) => recent::remember(&mut self.recent, machine, &url, &title),
            _ => false,
        };
        if remembered {
            self.keep_recent(cx);
        }
        self.agent_told(first, cx);
        self.comment_s_page_came(cx);
        self.sync_marks(cx);
        self.sync_console(cx);
        cx.notify();
    }

    /// Tells gasho-daemon that the frames up to `seq` were taken, or passed over.
    fn took(&self, seq: u64, cx: &mut Context<Self>) {
        if let Some(open) = self.open() {
            let view = open.id.clone();
            self.send(Request::FrameAck { view, seq }, cx);
        }
    }

    fn frame(&mut self, frame: Frame, cx: &mut Context<Self>) {
        let Some(open) = self.view_mut(&frame.view) else {
            return;
        };
        let shown = open.state.as_ref().and_then(|state| state.tab.as_deref());
        if !open.frames.take(frame.seq, &frame.tab, shown) {
            self.took(frame.seq, cx);
        } else if open.decoding.is_some() {
            // The one it takes the place of is told taken with it.
            open.next = Some(frame);
        } else {
            self.decode(frame, cx);
        }
    }

    /// Decodes the frame off the window's thread, one at a time.
    fn decode(&mut self, frame: Frame, cx: &mut Context<Self>) {
        let svg = cx.svg_renderer();
        let Some(open) = self.open_mut() else { return };
        let (view, tab, seq) = (frame.view.clone(), frame.tab.clone(), frame.seq);
        let work = cx.background_executor().spawn(async move {
            let format = gpui::ImageFormat::from_mime_type(&frame.mime)?;
            let file = gpui::Image::from_bytes(format, decode_base64(&frame.data)?);
            Some(Drawn {
                image: file.to_image_data(svg).ok()?,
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
                if this.view_mut(&view).is_some() {
                    this.decoded(&tab, seq, drawn, cx);
                }
            })
            .ok();
        }));
    }

    fn decoded(&mut self, tab: &str, seq: u64, drawn: Option<Drawn>, cx: &mut Context<Self>) {
        let Some(open) = self.open_mut() else { return };
        open.decoding = None;
        let next = open.next.take();
        let shown = open.state.as_ref().and_then(|state| state.tab.as_deref()) == Some(tab);
        match drawn.filter(|_| shown) {
            Some(drawn) => {
                let before = open.frame.replace(drawn);
                let seen = open.seen;
                release(before, cx);
                if !seen {
                    self.frame_drawn(cx);
                }
                self.follow_comment_bubble();
                self.pick_in_frame(cx);
                cx.notify();
            }
            None => self.took(seq, cx),
        }
        if let Some(next) = next {
            self.decode(next, cx);
        }
    }

    /// The frame is on the screen: gasho-daemon may send another.
    fn frame_drawn(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open_mut() else { return };
        if let Some(drawn) = open.frame.as_mut().filter(|drawn| !drawn.taken) {
            drawn.taken = true;
            let seq = drawn.seq;
            self.took(seq, cx);
        }
    }

    fn refused(&mut self, refused: browser::Refused, cx: &mut Context<Self>) {
        if let Some(view) = &refused.view
            && self.view_mut(view).is_none()
        {
            return;
        }
        match refused.message.as_str() {
            "browser.data.clear" => {
                let request = refused.request_id.unwrap_or_default();
                self.ask(cx, move |root, cx| {
                    root.browser_data_answered(&request, Some(refused.error), cx);
                });
            }
            "browser.navigate"
            | "browser.tab.add"
            | "browser.tab.close"
            | "browser.tab.select"
            | "browser.history"
            | "browser.install"
            | "browser.selection.get"
            | "browser.select.choose" => {
                if let Some(open) = self.open_mut() {
                    open.adding = false;
                    open.then = None;
                    open.copying = None;
                }
                self.say(refused.error.into(), cx);
            }
            "browser.control" => {
                self.control_refused(cx);
                self.say(refused.error.into(), cx);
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
        let Some(open) = self.open_mut().filter(|open| open.ports.asked.is_none()) else {
            return;
        };
        open.ports.asked = Some(request.clone());
        let ask = Request::PortsGet {
            view: open.id.clone(),
            request_id: request.clone(),
        };
        self.send(ask, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, _| {
                if let Some(open) = this.open_mut() {
                    open.ports.asked.take_if(|asked| *asked == request);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Asks for the text selected in the page, which goes into the clipboard; `cut`, it goes from the page then.
    fn copy_selection(&mut self, cut: bool, cx: &mut Context<Self>) {
        let request = self.request_id();
        let Some(open) = self.open_mut() else { return };
        let Some(tab) = open.page().map(|tab| tab.id.clone()) else {
            return;
        };
        open.copying = Some(Copying {
            request: request.clone(),
            tab: tab.clone(),
            cut,
        });
        let ask = Request::SelectionGet {
            view: open.id.clone(),
            request_id: request.clone(),
            tab,
        };
        self.send(ask, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, cx| {
                let late = (this.open_mut())
                    .and_then(|open| open.copying.take_if(|copying| copying.request == request))
                    .is_some();
                if late {
                    let error = ("error", i18n::text(NO_ANSWER).into());
                    this.say(i18n::text_with("browser-not-copied", [error]).into(), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn selection(&mut self, selection: browser::Selection, cx: &mut Context<Self>) {
        let Some(open) = self.view_mut(&selection.view) else {
            return;
        };
        let Some(copying) = open.copying.take_if(|copying| copying.request == selection.request_id) else {
            return;
        };
        // Another tab may be shown by now, whose text was not asked for.
        let cut = copying.cut && open.tab().is_some_and(|tab| tab.id == copying.tab);
        if let Some(error) = selection.error {
            self.say(error.into(), cx);
            return;
        }
        if selection.text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(selection.text));
        if selection.truncated {
            self.say(i18n::text("browser-copied-in-part").into(), cx);
        } else if cut {
            self.delete_selection(cx);
        }
    }
}

/// What is done in the bars.
impl Browser {
    fn toggle_menu(&mut self, menu: BarMenu, cx: &mut Context<Self>) {
        let just_closed = (self.menu_dismissed.take())
            .is_some_and(|(closed, at)| closed == menu && at.elapsed() < Duration::from_millis(300));
        self.menu = (self.menu != Some(menu) && !just_closed).then_some(menu);
        cx.notify();
    }

    fn dismiss_menu(&mut self, cx: &mut Context<Self>) {
        self.menu_dismissed = self.menu.take().map(|menu| (menu, Instant::now()));
        cx.notify();
    }

    fn pick_width(&mut self, width: PageWidth, cx: &mut Context<Self>) {
        self.menu = None;
        self.width = width;
        self.resize(cx);
        cx.notify();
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

    /// The panel takes the conversation's place, or is beside it again: the window is laid out by it.
    fn toggle_full(&mut self, cx: &mut Context<Self>) {
        self.full = !self.full;
        self.ask(cx, |_, cx| cx.notify());
        cx.notify();
    }

    fn close_panel(&self, cx: &mut Context<Self>) {
        self.ask(cx, |root, cx| root.close_panel(cx));
    }

    /// Opens a tab, whose address is to be written, or that opens `url`.
    fn add_tab(&mut self, url: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.release_page(cx);
        let writes = url.is_none();
        let Some(open) = self.open_mut() else { return };
        open.adding = writes;
        let view = open.id.clone();
        self.send(Request::TabAdd { view, url }, cx);
        if writes {
            self.write_address("", window, cx);
        }
    }

    fn select_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        self.comments.goes_elsewhere();
        self.release_page(cx);
        if let Some(view) = self.open().map(|open| open.id.clone()) {
            self.send(Request::TabSelect { view, tab }, cx);
        }
    }

    /// Closes the tab, and the panel with the last.
    fn close_tab(&mut self, tab: String, cx: &mut Context<Self>) {
        let Some(open) = self.open().filter(|open| !open.acts_in(&tab)) else {
            return;
        };
        let last = open.state.as_ref().is_some_and(|state| state.tabs.len() == 1);
        let view = open.id.clone();
        self.send(Request::TabClose { view, tab }, cx);
        if last {
            self.close_panel(cx);
        }
    }

    fn history(&self, action: History, cx: &mut Context<Self>) {
        let Some(open) = self.open().filter(|open| !open.acts()) else {
            return;
        };
        let Some(tab) = open.tab().filter(|tab| !tab.url.is_empty()) else {
            return;
        };
        let (view, tab) = (open.id.clone(), tab.id.clone());
        self.send(Request::History { view, tab, action }, cx);
    }

    fn install(&self, cx: &mut Context<Self>) {
        if let Some(view) = self.open().map(|open| open.id.clone()) {
            self.send(Request::Install { view }, cx);
        }
    }

    /// Opens `url` in the tab shown; in the one asked for, once it is there.
    fn go(&mut self, url: String, cx: &mut Context<Self>) {
        if (self.open()).is_some_and(|open| open.acts() && !open.adding) {
            return;
        }
        self.comments.goes_elsewhere();
        self.editing = false;
        self.address_error = None;
        self.focus_page = true;
        let Some(open) = self.open_mut() else { return };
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
            self.send(request, cx);
        }
        cx.notify();
    }

    /// The address is written, from `text`, all of it selected.
    fn write_address(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = true;
        self.menu = None;
        self.address_error = None;
        self.address.update(cx, |address, cx| {
            address.set_text(text, cx);
            address.select_all(cx);
        });
        window.focus(&self.address.focus_handle(cx), cx);
        self.ask_ports(cx);
        cx.notify();
    }

    fn address_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Submit => {
                let typed = self.address.read(cx).text().to_owned();
                match address::read(&typed) {
                    Ok(url) => self.go(url, cx),
                    Err(error) => self.address_error = Some(error),
                }
            }
            InputEvent::Edited => self.address_error = None,
            _ => {}
        }
        // Leaving the field ends the writing, as the panel is drawn ([`Self::sync_focus`]).
        cx.notify();
    }

    /// Esc in the panel closes what is open over it, then stops writing the address, then the comment, then the picking
    /// of an element; whether it did.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.menu.is_some() {
            self.menu = None;
        } else if self.editing {
            self.editing = false;
            self.address_error = None;
            window.focus(&self.focus, cx);
        } else if self.comments.bubble.is_some() {
            self.close_comment_bubble(cx);
        } else if self.picking() {
            self.end_picking(cx);
        } else {
            return false;
        }
        cx.notify();
        true
    }

    /// As the panel is drawn: the page takes the keys it was to take, and the address is written only in its field.
    fn sync_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.focus_page) {
            window.focus(&self.focus, cx);
        }
        self.focus_comment_field(window, cx);
        if self.select_open() && !self.focus.is_focused(window) {
            self.answer_select(false, cx);
        }
        if self.editing && !self.address.focus_handle(cx).is_focused(window) {
            self.editing = false;
            self.address_error = None;
        }
    }

    fn ask_data(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        if let Some(of) = self.of.clone() {
            self.ask(cx, |root, cx| root.ask_browser_data(of, cx));
        }
        cx.notify();
    }
}
