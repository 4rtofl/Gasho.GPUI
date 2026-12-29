// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The HTML an agent puts in its reply (4rtofl/Gasho.Epic#1787): the messages of a view on it (Gasho.Hub's
//! `docs/reply-html.md`), where its cards go in the reply, and how much of a page a card shows and asks for. The images
//! of the page, and what is done in it, are as the IntegratedBrowser's ([`crate::browser`]). Gasho Canary's alone
//! (docs/canary.md).

pub mod source;

use serde::{Deserialize, Serialize};

use crate::browser::{Input, Rect, SelectList};
use crate::i18n;
use crate::markdown::{Inline, js_space};

/// How much of a page its card shows until the rest is asked for, in CSS px: also the height the page is first laid out
/// in.
pub const CAP: f32 = 400.;
/// How much taller than [`CAP`] a page can be for its card to show all of it all the same.
pub const SLACK: f32 = 80.;
/// The sides of the page that can be asked for, in CSS px.
const SIDES: std::ops::RangeInclusive<f32> = 100.0..=4096.0;
/// How fine a frame can be asked for.
const SCALES: std::ops::RangeInclusive<f32> = 1.0..=4.0;
/// The most views open at a time: gasho-hub refuses the 17th of a connection.
pub const MAX_VIEWS: usize = 14;
/// Told as this many, there may be more.
const MANY_BLOCKED: u32 = 10_000;
/// The tool an agent puts HTML in its reply with.
const SHOW_TOOL: &str = "html_show";

/// Where a view is shown: in the reply, whole and moved by the conversation, or in the panel, which scrolls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Card,
    Panel,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn other(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// What of a page in a card is seen, in CSS px from the top of the whole page.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Range {
    pub top: f32,
    pub height: f32,
}

/// Where and how large a view is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Layout {
    /// The app's number of it: 1 as the view is opened, one more each time it changes. A frame tells its own.
    pub layout: u32,
    pub place: Place,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    /// In a card, what is seen: with none, nothing is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
}

impl Layout {
    /// A view `width` by `height` large, of a window `scale` fine, as its first layout.
    pub fn new(place: Place, (width, height): (f32, f32), scale: f32) -> Self {
        let side = |side: f32| side.floor().clamp(*SIDES.start(), *SIDES.end()) as u32;
        Self {
            layout: 1,
            place,
            width: side(width),
            height: side(height),
            scale: scale.clamp(*SCALES.start(), *SCALES.end()),
            range: None,
        }
    }

    /// Whether `other` is of the same place and size.
    pub fn is_as(&self, other: &Self) -> bool {
        (self.place, self.width, self.height, self.scale) == (other.place, other.width, other.height, other.scale)
    }
}

/// What the app asks of the HTML in a reply.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Request {
    #[serde(rename = "html.open", rename_all = "camelCase")]
    Open {
        request_id: String,
        machine: String,
        session_id: String,
        ticket: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        page: Option<String>,
        theme: Theme,
        #[serde(flatten)]
        layout: Layout,
    },
    #[serde(rename = "html.close")]
    Close { view: String },
    #[serde(rename = "html.show")]
    Show {
        view: String,
        shown: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        range: Option<Range>,
    },
    #[serde(rename = "html.layout")]
    Layout {
        view: String,
        #[serde(flatten)]
        layout: Layout,
    },
    #[serde(rename = "html.page.select")]
    PageSelect { view: String, page: String },
    #[serde(rename = "html.reload")]
    Reload { view: String, page: String },
    #[serde(rename = "html.theme")]
    Theme { view: String, theme: Theme },
    #[serde(rename = "html.input")]
    Input { view: String, page: String, input: Input },
    /// Every frame up to `seq` was taken.
    #[serde(rename = "html.frame.ack")]
    FrameAck { view: String, seq: u64 },
    #[serde(rename = "html.selection.get", rename_all = "camelCase")]
    SelectionGet {
        view: String,
        request_id: String,
        page: String,
    },
    /// What was chosen of the list `id` of a `<select>`, all of it; none, it was given up.
    #[serde(rename = "html.select.choose")]
    SelectChoose {
        view: String,
        page: String,
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        selected: Option<Vec<usize>>,
    },
    /// `offset`: 0, or the `next` of the part before.
    #[serde(rename = "html.source.get", rename_all = "camelCase")]
    SourceGet {
        view: String,
        request_id: String,
        page: String,
        offset: u64,
    },
}

/// Why there is no view, or not any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// The working server is not connected.
    Offline,
    /// gasho-daemon put the view away while it was not seen: it is opened again as it is next seen, and nothing is said.
    Idle,
    /// What the text sent with it says.
    #[serde(other)]
    Other,
}

/// The answer to [`Request::Open`]: the view, or why there is none.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    pub request_id: String,
    pub machine: String,
    pub view: Option<String>,
    pub error: Option<String>,
    pub reason: Option<Reason>,
}

/// All there is to know of the pages: it takes the place of the one before.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct State {
    pub view: String,
    /// Where it came from, from the session's folder.
    pub path: String,
    pub pages: Vec<Page>,
    /// The page shown: the one picked last, here or by a link the person followed in a page.
    pub page: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    /// The height of the whole page in a card, in CSS px, once it is measured.
    pub height: Option<f32>,
    /// It is taller than `height` tells.
    #[serde(default)]
    pub cut: bool,
    /// It answers a change of the theme.
    #[serde(default)]
    pub themed: bool,
    /// Why this page is not shown; the others go on.
    pub error: Option<PageError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageError {
    pub text: String,
}

/// A part of the page, as an image: the whole width from `top` in a card, what is seen in a panel.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub view: String,
    pub page: String,
    /// The number of the layout it was drawn in.
    pub layout: u32,
    /// Counts the frames of the view, whatever page they are of.
    pub seq: u64,
    pub mime: String,
    pub top: f32,
    /// What it shows, in CSS px, whatever the image's own size.
    pub css_width: f32,
    pub css_height: f32,
    /// In base64.
    pub data: String,
}

// Not what the page shows, which no log keeps.
impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Frame")
            .field("view", &self.view)
            .field("page", &self.page)
            .field("layout", &self.layout)
            .field("seq", &self.seq)
            .field("data", &self.data.len())
            .finish_non_exhaustive()
    }
}

/// Everything the page was kept from: it takes the place of what was told before.
#[derive(Clone, PartialEq, Deserialize)]
pub struct Blocked {
    pub view: String,
    pub page: String,
    /// How many, those not in `targets` too.
    pub count: u32,
    #[serde(default)]
    pub targets: Vec<Target>,
}

// Not where the page went to, which no log keeps.
impl std::fmt::Debug for Blocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Blocked")
            .field("view", &self.view)
            .field("page", &self.page)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

/// An address the page was kept from, as text: it is never opened.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct Target {
    pub url: String,
}

impl Blocked {
    /// What the card says of it; nothing where the page was kept from nothing.
    pub fn says(&self) -> Option<String> {
        match self.count {
            0 => None,
            MANY_BLOCKED.. => Some(i18n::text_with("html-blocked-many", [("count", MANY_BLOCKED.into())])),
            count => Some(i18n::text_with("html-blocked", [("count", count.into())])),
        }
    }
}

/// What has the keys in the page: where its cursor is, or itself. Without `rect`, nothing has.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Focus {
    pub view: String,
    pub page: String,
    /// It is a field that takes text.
    pub editable: bool,
    pub rect: Option<Rect>,
}

/// The page in a card went to show this, at the person's input: the conversation is to be moved to it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reveal {
    pub view: String,
    pub page: String,
    pub rect: Rect,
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

/// The list of a `<select>` opened by this view's input; without `list`, it closed.
#[derive(Clone, PartialEq, Deserialize)]
pub struct Select {
    pub view: String,
    pub page: String,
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

/// The view ended: another is to be opened.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Closed {
    pub view: String,
    pub reason: Reason,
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

/// Whether `name` is a call of the tool that puts HTML in a reply: each agent names the tools of an MCP server its own
/// way.
pub fn is_show_tool(name: &str) -> bool {
    name.strip_suffix(SHOW_TOOL)
        .is_some_and(|before| before.chars().next_back().is_none_or(|c| !c.is_ascii_alphanumeric()))
}

/// The file or the folder a call of that tool shows, as far as its input can be read.
pub fn shown_path(input: &str) -> Option<String> {
    let input: serde_json::Value = serde_json::from_str(input).ok()?;
    Some(input.get("path")?.as_str()?.to_owned())
}

/// The ticket of a line that has nothing else.
fn ticket(line: &str) -> Option<&str> {
    let ticket = line.trim_matches(js_space).strip_prefix("[html:")?.strip_suffix(']')?;
    let written = |c: u8| c.is_ascii_digit() || c.is_ascii_lowercase();
    (ticket.len() == 12 && ticket.bytes().all(written)).then_some(ticket)
}

/// A part of a paragraph.
#[derive(Debug, PartialEq)]
pub enum Part {
    Text(Vec<Inline>),
    /// A card, as the caller numbers them.
    Card(usize),
}

/// `spans`, a paragraph of a reply that is in no list and no quote, with the lines that are tickets apart from the
/// others; none where no line is. `card` gives the card of a ticket: of one it does not know, or has given before, the
/// line stays as it is written.
pub fn parts(spans: &[Inline], mut card: impl FnMut(&str) -> Option<usize>) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    let mut text: Vec<&[Inline]> = Vec::new();
    let mut found = false;
    let flush = |text: &mut Vec<&[Inline]>, parts: &mut Vec<Part>| {
        let lines = std::mem::take(text);
        if !lines.is_empty() {
            parts.push(Part::Text(lines.join(&Inline::Break)));
        }
    };
    for line in spans.split(|span| *span == Inline::Break) {
        let written: Option<String> = (line.iter())
            .map(|span| match span {
                Inline::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        match written.as_deref().and_then(ticket).and_then(&mut card) {
            Some(number) => {
                flush(&mut text, &mut parts);
                parts.push(Part::Card(number));
                found = true;
            }
            None => text.push(line),
        }
    }
    flush(&mut text, &mut parts);
    found.then_some(parts)
}

/// Whether a card shows the start alone of a page `height` high until the rest is asked for.
pub fn is_cut(height: f32) -> bool {
    height > CAP + SLACK
}

/// How much a card shows of a page `height` high, all of it once it is `open`.
pub fn shown_height(height: f32, open: bool) -> f32 {
    if is_cut(height) && !open { CAP } else { height }
}

/// What to ask for of a page of which a card shows `height`, while what is `seen` of it goes from its top so far, and as
/// far: half as much more over it and under it, for a scroll to find it there.
pub fn range(seen: (f32, f32), height: f32) -> Option<Range> {
    let (top, bottom) = (seen.0.max(0.), seen.1.min(height));
    if bottom <= top {
        return None;
    }
    let more = (bottom - top) / 2.;
    let top = (top - more).max(0.).floor();
    let bottom = (bottom + more).min(height).ceil();
    Some(Range {
        top,
        height: (bottom - top).clamp(1., *SIDES.end()),
    })
}

/// Whether `told` is still enough while `seen` is what is seen of a page of which a card shows `height`: a quarter as
/// much more is left over it and under it.
pub fn is_enough(told: Range, seen: (f32, f32), height: f32) -> bool {
    let (top, bottom) = (seen.0.max(0.), seen.1.min(height));
    let more = (bottom - top) / 4.;
    let end = told.top + told.height;
    told.top <= (top - more).max(0.) && end >= (bottom + more).min(height).min(told.top + *SIDES.end())
}

/// A view, for [`to_close`] to pick from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    /// It is seen, or in the panel.
    pub held: bool,
    /// Something was done in it, which goes with it.
    pub used: bool,
    /// When it was last seen, as a number that grows.
    pub seen_at: u64,
}

/// Which of `views` are to be closed for one more to be opened: those with nothing done in them first, and of them those
/// not seen for the longest. Those that are held stay, whatever their number.
pub fn to_close(views: &[Kept]) -> Vec<usize> {
    let mut free: Vec<usize> = (0..views.len()).filter(|&i| !views[i].held).collect();
    free.sort_by_key(|&i| (views[i].used, views[i].seen_at));
    free.truncate((views.len() + 1).saturating_sub(MAX_VIEWS));
    free
}
