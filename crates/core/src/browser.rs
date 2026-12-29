// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The IntegratedBrowser (4rtofl/Gasho.Epic#1554): the messages of a view on a session's browser (Gasho.Hub's
//! `docs/browser.md`), which frames of it to draw, and where a place of the panel is in the page. Gasho Canary's alone
//! (docs/canary.md).

pub mod address;
pub mod comments;
pub mod console;
pub mod cursor;
pub mod input;
pub mod recent;
pub mod shot;

use serde::{Deserialize, Serialize};

pub use input::Input;

/// The sides of the page that can be asked for, in CSS px.
const SIDES: std::ops::RangeInclusive<f32> = 100.0..=4096.0;
/// How fine a frame can be asked for.
const SCALES: std::ops::RangeInclusive<f32> = 1.0..=4.0;
/// What is left around a page as wide as a device.
pub const DEVICE_MARGIN: f32 = 12.;

/// What the app asks of a session's browser.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Request {
    #[serde(rename = "browser.open", rename_all = "camelCase")]
    Open {
        request_id: String,
        machine: String,
        session_id: String,
        width: u32,
        height: u32,
        scale: f32,
    },
    #[serde(rename = "browser.close")]
    Close { view: String },
    #[serde(rename = "browser.show")]
    Show { view: String, shown: bool },
    #[serde(rename = "browser.resize")]
    Resize {
        view: String,
        width: u32,
        height: u32,
        scale: f32,
    },
    #[serde(rename = "browser.tab.add")]
    TabAdd {
        view: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        url: Option<String>,
    },
    #[serde(rename = "browser.tab.close")]
    TabClose { view: String, tab: String },
    #[serde(rename = "browser.tab.select")]
    TabSelect { view: String, tab: String },
    #[serde(rename = "browser.navigate")]
    Navigate { view: String, tab: String, url: String },
    #[serde(rename = "browser.history")]
    History { view: String, tab: String, action: History },
    #[serde(rename = "browser.input")]
    Input { view: String, tab: String, input: Input },
    /// Every frame up to `seq` was taken.
    #[serde(rename = "browser.frame.ack")]
    FrameAck { view: String, seq: u64 },
    #[serde(rename = "browser.selection.get", rename_all = "camelCase")]
    SelectionGet {
        view: String,
        request_id: String,
        tab: String,
    },
    /// What was chosen of the list `id` of a `<select>`, all of it; none, it was given up.
    #[serde(rename = "browser.select.choose")]
    SelectChoose {
        view: String,
        tab: String,
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        selected: Option<Vec<usize>>,
    },
    /// Which element is at a place of the page.
    #[serde(rename = "browser.element.get", rename_all = "camelCase")]
    ElementGet {
        view: String,
        request_id: String,
        tab: String,
        x: f32,
        y: f32,
    },
    /// Scrolls to an element.
    #[serde(rename = "browser.element.reveal")]
    ElementReveal {
        view: String,
        tab: String,
        selector: Vec<String>,
    },
    /// The elements whose places come with each frame of the tab ([`Frame::marks`]), in place of those before.
    #[serde(rename = "browser.marks.set")]
    MarksSet {
        view: String,
        tab: String,
        marks: Vec<Mark>,
    },
    #[serde(rename = "browser.console.get", rename_all = "camelCase")]
    ConsoleGet {
        view: String,
        request_id: String,
        tab: String,
    },
    #[serde(rename = "browser.ports.get", rename_all = "camelCase")]
    PortsGet { view: String, request_id: String },
    #[serde(rename = "browser.data.clear", rename_all = "camelCase")]
    DataClear { view: String, request_id: String },
    /// Takes the tab an agent operates over from it, or gives it back.
    #[serde(rename = "browser.control")]
    Control { view: String, to: Control },
    /// Fetches Chromium: sent only as the person asks for it.
    #[serde(rename = "browser.install")]
    Install { view: String },
}

/// How many marks a tab has at the most.
pub const MAX_MARKS: usize = 100;

/// An element whose place is told with each frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mark {
    pub id: String,
    /// The page it is in: elsewhere it has no place.
    pub url: String,
    pub selector: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum History {
    Back,
    Forward,
    Reload,
    Stop,
}

/// Who is to operate the tab an agent works in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    User,
    Agent,
}

/// The answer to [`Request::Open`]: the view, or why there is none.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    pub request_id: String,
    pub machine: String,
    pub view: Option<String>,
    pub error: Option<String>,
}

/// All there is to know of the browser and its tabs: it takes the place of the one before.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct State {
    pub view: String,
    pub status: Status,
    #[serde(default)]
    pub tabs: Vec<Tab>,
    /// The tab the view shows.
    pub tab: Option<String>,
    /// The agent that operates the browser, from when it begins until it is done.
    pub agent: Option<Agent>,
    pub install: Option<Install>,
    pub error: Option<String>,
}

impl State {
    /// The tab the view shows.
    pub fn shown(&self) -> Option<&Tab> {
        let id = self.tab.as_ref()?;
        self.tabs.iter().find(|tab| tab.id == *id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Agent {
    /// The tab it operates.
    pub tab: String,
    pub state: AgentState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentState {
    /// The person took the tab over, and the agent waits.
    Held,
    /// The agent operates its tab: gasho-daemon drops what the person does in it. Also a state this app does not know,
    /// from which the tab can be taken over all the same.
    #[serde(other)]
    Acting,
}

/// What a session's card and header say of its browser.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub agent: Option<AgentState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Starting,
    Ready,
    /// The working server has no Chromium: [`Request::Install`] fetches it.
    Missing,
    Installing,
    /// Also one this app does not know, which it can only open again.
    #[serde(other)]
    Failed,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: String,
    /// Empty for an empty tab, which the app draws.
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub loading: bool,
    #[serde(default)]
    pub can_back: bool,
    #[serde(default)]
    pub can_forward: bool,
    /// How many errors its Console has.
    #[serde(default)]
    pub errors: u32,
    /// Why its page is not shown.
    pub error: Option<PageError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageError {
    pub kind: PageErrorKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageErrorKind {
    /// Nothing listens at the address.
    Refused,
    #[serde(other)]
    Other,
}

/// How many bytes of Chromium are fetched.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Install {
    pub received: f64,
    pub total: Option<f64>,
}

/// The whole of what is seen of the page, as an image.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub view: String,
    pub tab: String,
    /// Counts the frames of the view, whatever tab they are of.
    pub seq: u64,
    pub mime: String,
    /// The page's size in its own coordinates, which the image is drawn over whatever its own size.
    pub css_width: f32,
    pub css_height: f32,
    /// Where the elements of [`Request::MarksSet`] are in it, all of them.
    #[serde(default)]
    pub marks: Vec<MarkPlace>,
    /// In base64.
    pub data: String,
}

// Not what the page shows, which no log keeps.
impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Frame")
            .field("view", &self.view)
            .field("tab", &self.tab)
            .field("seq", &self.seq)
            .field("data", &self.data.len())
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MarkPlace {
    pub id: String,
    /// None: the element is not in the page.
    pub rect: Option<Rect>,
}

/// The answer to [`Request::ElementGet`]: with neither, nothing is there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub view: String,
    pub request_id: String,
    pub tab: String,
    pub element: Option<Element>,
    pub error: Option<String>,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct Element {
    /// Its tag and its first class ("button.btn").
    pub label: String,
    /// What it is and is called to a screen reader: never what a field holds.
    pub role: Option<String>,
    pub name: Option<String>,
    /// CSS selectors: one, after one for each frame and each host of a shadow tree it is in.
    pub selector: Vec<String>,
    pub rect: Rect,
    /// The address of its tab.
    pub url: String,
}

// Not what the page says, which no log keeps.
impl std::fmt::Debug for Element {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Element")
            .field("label", &self.label)
            .field("rect", &self.rect)
            .finish_non_exhaustive()
    }
}

/// Whether the addresses are of the same page: but for what follows `#`.
pub fn same_page(a: &str, b: &str) -> bool {
    a.split('#').next() == b.split('#').next()
}

/// Whether a line ends at it, but "\n" and "\r".
fn breaks_a_line(c: char) -> bool {
    matches!(c, '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether the page has the keys in a field that takes text, and where its cursor is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Focus {
    pub view: String,
    pub tab: String,
    pub editable: bool,
    pub rect: Option<Rect>,
}

/// The list of a `<select>` opened by this view's input, which the app draws: no frame has it. Without `list`, it closed.
#[derive(Clone, PartialEq, Deserialize)]
pub struct Select {
    pub view: String,
    pub tab: String,
    pub id: String,
    pub list: Option<SelectList>,
}

// Not what the page offers, which no log keeps.
impl std::fmt::Debug for Select {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Select")
            .field("view", &self.view)
            .field("id", &self.id)
            .field("options", &self.list.as_ref().map(|list| list.options.len()))
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct SelectList {
    /// The `<select>`.
    pub rect: Rect,
    /// An option's number is its place here, from 0.
    pub options: Vec<SelectOption>,
    #[serde(default)]
    pub selected: Vec<usize>,
    /// Any number of them may be selected.
    #[serde(default)]
    pub multiple: bool,
    /// There are more options than these.
    #[serde(default)]
    pub truncated: bool,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct SelectOption {
    pub label: String,
    /// The name of its `<optgroup>`.
    pub group: Option<String>,
    #[serde(default)]
    pub disabled: bool,
}

/// The view ended: another is to be opened.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Closed {
    pub view: String,
    pub error: String,
}

/// A message refused, whose type is `message`: the view goes on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refused {
    pub view: Option<String>,
    pub message: String,
    pub request_id: Option<String>,
    pub error: String,
}

/// The text selected in the page.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub view: String,
    pub request_id: String,
    #[serde(default)]
    pub text: String,
    /// Only the start of it.
    #[serde(default)]
    pub truncated: bool,
    pub error: Option<String>,
}

// Not the text, which no log keeps.
impl std::fmt::Debug for Selection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Selection")
            .field("view", &self.view)
            .field("text", &self.text.len())
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// The ports the person's programs listen on, on the working server.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ports {
    pub view: String,
    pub request_id: String,
    #[serde(default)]
    pub ports: Vec<Port>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Port {
    pub port: u16,
    /// The program's name.
    pub process: Option<String>,
}

/// The cookies and the data kept are gone, or why they are not.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataCleared {
    pub view: String,
    pub request_id: String,
    pub error: Option<String>,
}

/// A rectangle in the page's coordinates: CSS px from the top left of what is seen of it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Which frames are drawn: those of the tab shown, each newer than the one before.
#[derive(Debug, Default)]
pub struct Frames {
    newest: u64,
}

impl Frames {
    /// Whether the frame `seq` of `tab` is to be drawn, while `shown` is the tab the view shows.
    pub fn take(&mut self, seq: u64, tab: &str, shown: Option<&str>) -> bool {
        let taken = shown == Some(tab) && seq > self.newest;
        if taken {
            self.newest = seq;
        }
        taken
    }
}

/// How wide the page is laid out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PageWidth {
    /// As wide as the panel.
    #[default]
    Panel,
    Tablet,
    Phone,
}

impl PageWidth {
    pub const ALL: [Self; 3] = [Self::Panel, Self::Tablet, Self::Phone];

    /// The device's width, in CSS px.
    pub fn device(self) -> Option<f32> {
        match self {
            Self::Panel => None,
            Self::Tablet => Some(768.),
            Self::Phone => Some(390.),
        }
    }
}

/// The page asked for: its size in CSS px, and how many pixels of the image a CSS px is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

impl PageSize {
    /// The page asked for in a place `area` large (width, height) of a window `scale` fine: one image pixel for each of
    /// the screen's, a device's width shrunk to fit.
    pub fn of((width, height): (f32, f32), page: PageWidth, scale: f32) -> Self {
        let (width, height, shrunk) = match page.device() {
            None => (width, height, 1.),
            Some(device) => {
                let shrunk = ((width - DEVICE_MARGIN * 2.) / device).clamp(0.1, 1.);
                (device, (height - DEVICE_MARGIN * 2.) / shrunk, shrunk)
            }
        };
        let side = |side: f32| side.floor().clamp(*SIDES.start(), *SIDES.end()) as u32;
        Self {
            width: side(width),
            height: side(height),
            scale: (scale * shrunk).clamp(*SCALES.start(), *SCALES.end()),
        }
    }
}

/// Where the page is drawn in the window, and its size in its own coordinates: every place told to gasho-daemon, and
/// every place it tells, goes through here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSpace {
    /// The top left of the page in the window.
    pub origin: (f32, f32),
    /// The page's size in the window.
    pub size: (f32, f32),
    /// The page's size in CSS px: of the frame drawn, not of the one asked for.
    pub css: (f32, f32),
}

impl PageSpace {
    /// A page of `css` in the place at `origin`, `area` large: at its own size, or shrunk to fit, at the top in the
    /// middle.
    pub fn fit(origin: (f32, f32), area: (f32, f32), css: (f32, f32)) -> Option<Self> {
        if !(css.0 > 0. && css.1 > 0. && area.0 > 0. && area.1 > 0.) {
            return None;
        }
        let k = (area.0 / css.0).min(area.1 / css.1).min(1.);
        let size = (css.0 * k, css.1 * k);
        Some(Self {
            origin: (origin.0 + ((area.0 - size.0) / 2.).max(0.), origin.1),
            size,
            css,
        })
    }

    /// The place `at` of the window, in the page.
    pub fn to_page(&self, at: (f32, f32)) -> (f32, f32) {
        self.by_page((at.0 - self.origin.0, at.1 - self.origin.1))
    }

    /// The distance `by` of the window, in the page.
    pub fn by_page(&self, by: (f32, f32)) -> (f32, f32) {
        (by.0 / self.size.0 * self.css.0, by.1 / self.size.1 * self.css.1)
    }

    /// The place `at` of the page, in the window.
    pub fn to_window(&self, at: (f32, f32)) -> (f32, f32) {
        (
            self.origin.0 + at.0 / self.css.0 * self.size.0,
            self.origin.1 + at.1 / self.css.1 * self.size.1,
        )
    }

    /// The rectangle `rect` of the page, in the window.
    pub fn rect_to_window(&self, rect: Rect) -> Rect {
        let (x, y) = self.to_window((rect.x, rect.y));
        Rect {
            x,
            y,
            width: rect.width / self.css.0 * self.size.0,
            height: rect.height / self.css.1 * self.size.1,
        }
    }

    /// Whether the place `at` of the window is in the page.
    pub fn holds(&self, at: (f32, f32)) -> bool {
        let (x, y) = (at.0 - self.origin.0, at.1 - self.origin.1);
        (0. ..self.size.0).contains(&x) && (0. ..self.size.1).contains(&y)
    }
}
