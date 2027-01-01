// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Markdown drawn as gasho-web's `MarkdownText` and `UserMarkdown` draw it (`components/markdown.tsx`), with its code
//! blocks as `CodeBlock` (`components/ui/ai-response.tsx`): the blocks one under another with CSS's margins between
//! them, the larger of two that meet. In a card of a reply, as the card's own
//! `MarkdownBlocks` draws them ([`Look::Card`]).
//!
//! It draws values ([`Block`]): the app reads the text, says where its links go and what its images show, and draws what
//! is more than Markdown ([`Fence`], [`Paragraph`]).

use crate::theme::{EMERALD_TEXT, HIGHLIGHT, Shade, alpha, rgb};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Div, Element, ElementId, Font, FontStyle, FontWeight, Global, GlobalElementId, HighlightStyle,
    InspectorElementId, LayoutDirection, LayoutId, LineLayout, Pixels, Point, RenderImage, Rgba, ScrollEvent,
    ScrollHandle, SharedString, StrikethroughStyle, StyledText, TextAlign, UnderlineStyle, Window, canvas, div, img,
    prelude::*, px, relative,
};
use icu_segmenter::LineSegmenter;

use super::anim::{self, GroupHoverExt, HoverColorsExt, Slots, place};
use super::focus_ring::FocusRingExt;
use super::fonts::{self, MonoText, is_cjk, mono_text};
use super::icons::icon;
use super::md_input::code_rooms;
use super::reading;
use super::rich_text::{Follow, Inlines, Link, PeekKey, Peeks, Piece, RichText, Title, rich_text, runs_of};
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{BUTTON_KEYS, Stop, Stops};
use super::text_picks::{Copied, Kind, Laid, Mark, Path, TextPicks};
use super::texts;
use super::theme::*;
use super::touch::ScrollsAcross as _;

/// A block of a text, borrowed from what it was read into.
#[derive(Clone, Debug)]
pub enum Block<'a> {
    /// `#` to `######`.
    Heading {
        level: u8,
        spans: Vec<Inline<'a>>,
    },
    Paragraph(Vec<Inline<'a>>),
    /// A fenced or an indented code block, of the language `lang`.
    CodeBlock {
        lang: &'a str,
        code: &'a str,
        /// Whether its closing fence is not there (yet); none where that is not known.
        open: Option<bool>,
    },
    List(List<'a>),
    Quote(Vec<Block<'a>>),
    Table(Table<'a>),
    /// `---`, `***` or `___`.
    Rule,
    /// Raw HTML between the blocks, shown as it is here.
    Html(&'a str),
}

#[derive(Clone, Debug)]
pub struct List<'a> {
    pub ordered: bool,
    /// The number of its first item, which the others count on from.
    pub start: u32,
    /// Whether a blank line is between its items, or in one: its paragraphs are then paragraphs, with room around them.
    pub loose: bool,
    pub items: Vec<ListItem<'a>>,
}

impl List<'_> {
    /// A task list (`contains-task-list`): an item of it has a box.
    fn has_tasks(&self) -> bool {
        self.items.iter().any(|item| item.checked.is_some())
    }
}

#[derive(Clone, Debug)]
pub struct ListItem<'a> {
    /// A task's box: `[x]` checked, `[ ]` not.
    pub checked: Option<bool>,
    /// What [`CheckTask`] is given of its box, one that can be pressed: where it is in the text.
    pub mark: Option<usize>,
    pub blocks: Vec<Block<'a>>,
}

#[derive(Clone, Debug)]
pub struct Table<'a> {
    /// One for each column: none when it is not said.
    pub aligns: Vec<Option<TextAlign>>,
    pub head: Vec<Vec<Inline<'a>>>,
    /// Each with a cell for each column.
    pub rows: Vec<Vec<Vec<Inline<'a>>>>,
}

/// A part of a line of text.
#[derive(Clone, Debug)]
pub enum Inline<'a> {
    Text(&'a str),
    Break,
    Code(&'a str),
    Strong(Vec<Inline<'a>>),
    Emphasis(Vec<Inline<'a>>),
    Strike(Vec<Inline<'a>>),
    /// A link, or, with nowhere to go to, one that must not open.
    Link {
        label: Vec<Inline<'a>>,
        to: Option<LinkTo>,
    },
    Image {
        /// Its address as written.
        src: &'a str,
        /// What it is of, as written: its letters are among those the text is read by.
        alt: &'a str,
        /// What it says as a link to it.
        label: String,
        to: Option<LinkTo>,
        /// What it shows as a picture ([`Md::pictures`]): none where it is its link.
        picture: Option<Picture>,
    },
}

/// Where a link goes.
#[derive(Clone, Debug)]
pub struct LinkTo {
    /// What a click opens: none for a relative reference, which opens nothing here.
    pub href: Option<SharedString>,
    /// What it says once the pointer rests on it, in a card ([`Look::Card`]).
    pub title: Option<SharedString>,
    /// The issue or pull request whose card it opens.
    pub peek: Option<PeekKey>,
}

/// How long a copy button says it copied (`useCopy`).
pub const COPIED_FOR: Duration = Duration::from_millis(1800);

/// The body's line height (`leading-relaxed`), which its blocks keep unless they set their own.
const LEADING: f32 = 1.625;

/// The room on each side of a table's cell (`px-2.5`).
const CELL_X: f32 = 10.;

/// How much wider than its text a cell of a book's table is, for a word to fit whichever way its width and its cell's room
/// are rounded to the screen's pixels.
const CELL_SPARE: f32 = 2.;

/// How Markdown looks where it is drawn: as gasho-web's `MarkdownText` draws it, or in a card of a reply, as the card's
/// `MarkdownBlocks` does (`components/ui/ai-response.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Text,
    /// A list in a task's item has the margins of one in any item (`[&>ol]:my-1 [&>ul]:my-1`); bold text is in the
    /// text's full color (`text-foreground`, over the card's `text-foreground/90`); links and the images that are links
    /// are underlined in the muted color (`decoration-muted-foreground`), in the text's color under the pointer.
    Card,
}

/// What a link a card does not open says once the pointer rests on it (`Link`'s `title`).
const DISABLED_LINK: &str = "conversation-link-disabled";

/// Copies the code (the second) of the code block of a key (the first), which then says it copied.
pub type CopyCode = Rc<dyn Fn(&str, &str, &mut App)>;

/// Where a text's Markdown is drawn.
pub struct Md<'a> {
    pub scale: f32,
    pub look: Look,
    /// The focus of its controls.
    pub stops: &'a Stops,
    /// The key of the code block copied last, while its button says so.
    pub copied: Option<&'a str>,
    pub copy_code: CopyCode,
    /// The text (the second) of a code block said to be in a language (the first), as it is drawn.
    pub code: &'a dyn Fn(&str, SharedString) -> MonoText,
    /// Draws the code blocks that are more than code.
    pub fence: Option<DrawFence<'a>>,
    /// Draws the paragraphs that are more than their text.
    pub paragraph: Option<DrawParagraph<'a>>,
    /// The cards of its links to issues and pull requests ([`LinkTo::peek`]).
    pub peeks: Option<Peeks>,
    /// Its images are pictures, where they have one ([`Inline::Image`]).
    pub pictures: Option<Pictures<'a>>,
    /// Where its moving parts move, as [`place`] takes it: the box that stands for a picture being read pulses, a
    /// figure being made turns and pulses.
    pub layer: Option<&'a Slots>,
    /// Its text is picked out with the mouse: where its pieces of text say they are drawn.
    pub picks: &'a TextPicks,
    /// What scrolls it in the Viewer, over the conversation: Tab brings its links and its code into view there.
    pub on_viewer: Option<&'a ScrollHandle>,
    /// It is of a book, whose tables are written by no Markdown ([`TableLook::Book`]).
    pub of_book: bool,
    /// What a plugin's text has of its own.
    pub plugin: Option<OfPlugin<'a>>,
    pub cx: &'a App,
}

/// A code block that may be drawn as more than code ([`Md::fence`]).
pub struct Fence<'a> {
    pub key: &'a str,
    pub lang: &'a str,
    pub code: &'a str,
    /// [`Block::CodeBlock`]'s.
    pub open: Option<bool>,
    /// The blocks it is in.
    pub path: &'a Path,
}

/// Draws a code block of a text as more than code: none where it is drawn as code.
pub type DrawFence<'a> = &'a dyn Fn(&Fence, &Md) -> Option<AnyElement>;

/// A paragraph that may be drawn as more than its text ([`Md::paragraph`]): one in no list, whose items are lines of it.
pub struct Paragraph<'a> {
    pub key: &'a str,
    pub spans: &'a [Inline<'a>],
    /// The blocks it is in.
    pub path: &'a Path,
}

/// Draws a paragraph of a text as more than its text, each part of it going the way it is read: none where it is drawn
/// as its text.
pub type DrawParagraph<'a> = &'a dyn Fn(&Paragraph, &Md) -> Option<AnyElement>;

/// What a text of a plugin's view does on its own.
pub struct OfPlugin<'a> {
    /// Takes the links that do something else than open their URL.
    pub follow: Follow,
    /// Checks a task or not, by where its box is in the text ([`ListItem::mark`]):
    /// none while they are not pressed.
    pub task: Option<CheckTask>,
    /// The lines of its code set off, by their place in it, each with its color and its ground.
    pub tones: &'a [(usize, Rgba, Rgba)],
}

/// Checks the task whose box is there, or not.
pub type CheckTask = Rc<dyn Fn(usize, bool, &mut App)>;

/// Reads the image at a URL.
pub type ReadPicture = Rc<dyn Fn(&str, &mut App)>;

/// Where the images of a text are drawn as pictures (gasho-web's `ReplyImage`).
#[derive(Clone, Copy)]
pub struct Pictures<'a> {
    /// Reads the image at a URL.
    pub read: &'a ReadPicture,
    /// A picture is at most 70 % of it high (`max-h-[70vh]`).
    pub window_height: Pixels,
}

/// What an image of a text shows as a picture, for now.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Once read.
    pub image: Option<Arc<RenderImage>>,
    /// It is read from the session's folder, as the files panel reads it: a pulsing box stands for it meanwhile.
    pub folder: bool,
    /// It was not asked for yet: it is, once drawn, as gasho-web reads it once on the page.
    pub unread: bool,
}

/// How wide `image` is drawn at most: as wide as it is, and no higher than 70% of the window.
pub fn widest(image: &RenderImage, window_height: Pixels) -> f32 {
    let natural = image.size(0);
    let (width, height) = (natural.width.0 as f32, natural.height.0 as f32);
    width.min(width * f32::from(window_height) * 0.7 / height)
}

/// The blocks of a text (`BODY`): 14px, the first one's top margin and the last one's bottom margin left out.
pub fn body(key: &str, blocks: &[Block], md: &Md) -> AnyElement {
    let path = Path::new(key.to_owned(), Kind::Block);
    let rtl_screen = reading::from_right();
    stack(blocks.iter().enumerate().map(|(i, block)| {
        let flowed = md.block(&format!("{key}-{i}"), block, Place::Flow, false, &path);
        let element = if rtl_screen && !flowed.goes_itself && read_from(block) == Some(LayoutDirection::LeftToRight) {
            reading::left_to_right(flowed.element)
        } else {
            flowed.element
        };
        Flowed { element, ..flowed }
    }))
    .0
    .text_size(px(14. * md.scale))
    .line_height(relative(LEADING))
    .into_any_element()
}

/// The side that `block` is read from, by its first letter, as a browser's `dir="auto"`: an English reply starts at the
/// left on screens read from right to left too. None for what has no letters, and for a block of code, whose code alone
/// is from left to right, as is what a figure draws ([`Md::fence`]).
pub fn read_from(block: &Block) -> Option<LayoutDirection> {
    match block {
        Block::Paragraph(inlines) | Block::Heading { spans: inlines, .. } => spans_read_from(inlines),
        Block::List(list) => list_read_from(list),
        Block::Quote(blocks) => blocks.iter().find_map(read_from),
        Block::Table(table) => {
            let cells = |row: &Vec<Vec<Inline>>| row.iter().find_map(|cell| spans_read_from(cell));
            cells(&table.head).or_else(|| table.rows.iter().find_map(cells))
        }
        Block::CodeBlock { .. } | Block::Rule => None,
        Block::Html(text) => LayoutDirection::of_text(text),
    }
}

/// …as `inlines` are.
pub fn spans_read_from(inlines: &[Inline]) -> Option<LayoutDirection> {
    inlines.iter().find_map(|inline| match inline {
        Inline::Text(text) | Inline::Code(text) | Inline::Image { alt: text, .. } => LayoutDirection::of_text(text),
        Inline::Strong(inlines) | Inline::Emphasis(inlines) | Inline::Strike(inlines) => spans_read_from(inlines),
        Inline::Link { label, .. } => spans_read_from(label),
        Inline::Break => None,
    })
}

/// A block, and its margins above and under it.
struct Flowed {
    element: AnyElement,
    top: f32,
    bottom: f32,
    /// What is in it goes each the way it is read, whatever the letters of the block are ([`Md::paragraph`]).
    goes_itself: bool,
}

impl Flowed {
    fn new(element: impl IntoElement, top: f32, bottom: f32) -> Self {
        Self {
            element: element.into_any_element(),
            top,
            bottom,
            goes_itself: false,
        }
    }
}

/// Blocks one under another, two margins that meet collapsed to the larger: the first block's top margin and the last
/// one's bottom margin are the stack's own, to collapse with those around it.
fn stack(blocks: impl IntoIterator<Item = Flowed>) -> (Div, f32, f32) {
    let blocks: Vec<Flowed> = blocks.into_iter().collect();
    let (gaps, top, bottom) = collapse(blocks.iter().map(|block| (block.top, block.bottom)));
    let mut column = div().min_w_0().flex().flex_col();
    for (i, block) in blocks.into_iter().enumerate() {
        if i > 0 {
            column = column.child(div().flex_none().h(px(gaps[i - 1])));
        }
        column = column.child(block.element);
    }
    (column, top, bottom)
}

/// The room between blocks of these margins (above, under), and the margins of them all.
fn collapse(margins: impl IntoIterator<Item = (f32, f32)>) -> (Vec<f32>, f32, f32) {
    let mut gaps = Vec::new();
    let mut first = None;
    let mut under = 0f32;
    for (above, below) in margins {
        if first.is_none() {
            first = Some(above);
        } else {
            gaps.push(under.max(above));
        }
        under = below;
    }
    (gaps, first.unwrap_or(0.), under)
}

/// Where a block is: a list's item gives its paragraphs and lists other margins.
#[derive(Clone, Copy)]
enum Place {
    Flow,
    Item {
        /// An item of a task list (`task-list-item`): its paragraphs have no margins.
        task: bool,
        /// Its list has a blank line in it: its paragraphs are paragraphs, else only their text.
        loose: bool,
    },
}

impl Place {
    fn paragraph_margin(self) -> f32 {
        match self {
            Self::Flow => 8.,
            Self::Item {
                task: false,
                loose: true,
            } => 4.,
            Self::Item { .. } => 0.,
        }
    }

    /// How a paragraph's text is set apart in the copied text ([`Kind`]) where it is: as a paragraph's (`p`), or in
    /// none of its own, as the text right in an item of a list with no blank line in it (gasho-web's `MarkdownText`)
    /// or in an item's `div` (a card's `MarkdownBlocks`, whose items are `tight`), which both set it on lines of its
    /// own as the item does.
    fn paragraph(self, look: Look) -> Option<Kind> {
        match self {
            Self::Flow => Some(Kind::Paragraph),
            Self::Item { loose: true, .. } if look == Look::Text => Some(Kind::Paragraph),
            Self::Item { .. } => None,
        }
    }

    fn list_margin(self, look: Look) -> f32 {
        match self {
            Self::Item { task: false, .. } => 4.,
            Self::Item { task: true, .. } if look == Look::Card => 4.,
            _ => 8.,
        }
    }
}

/// How a heading of a level is drawn (`h1` to `h6` of `components/markdown.tsx`).
#[derive(Debug, PartialEq)]
struct Heading {
    /// `text-lg`, `text-base` or `text-sm`: its size, and its line height to it.
    size: f32,
    leading: f32,
    top: f32,
    bottom: f32,
    weight: FontWeight,
    /// `text-muted-foreground` (`h6`).
    muted: bool,
}

fn heading(level: u8) -> Heading {
    let (size, leading, top, bottom) = match level {
        1 => (18., 1.75 / 1.125, 20., 8.),
        2 => (16., 1.5, 20., 8.),
        3 => (14., 1.25 / 0.875, 16., 6.),
        _ => (14., 1.25 / 0.875, 12., 4.),
    };
    Heading {
        size,
        leading,
        top,
        bottom,
        weight: if level <= 4 {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        },
        muted: level == 6,
    }
}

/// The side that `list` is read from ([`read_from`]).
fn list_read_from(list: &List) -> Option<LayoutDirection> {
    (list.items.iter()).find_map(|item| item.blocks.iter().find_map(read_from))
}

/// The words that are quieter than the text: a list's numbers, a quote, what is struck. Markdown lies on gray grounds
/// too: a plan's, and that of what the person sent.
pub fn quiet() -> gpui::Rgba {
    MUTED_ON_GRAY()
}

/// The lines of Markdown: a quote's, a rule, a table's and those around code. Light's `--border` is opaque, and lost on
/// the ground of what the person sent: black at 10% is the same on white, and shows there too.
pub fn line() -> gpui::Rgba {
    if is_light() { overlay(0x1a) } else { border() }
}

/// The marker of a list's item, and its color: `1. ` in the muted color, `• ` in the text's (`list-disc`); none for a
/// task, nor for any item of a bulleted task list (`contains-task-list`, no `list-disc`). An ordered list's
/// `marker:text-muted-foreground` reaches the markers of every list in it (`numbered`) too.
fn marker(list: &List, item: usize, numbered: bool) -> Option<(String, Option<gpui::Rgba>)> {
    match (list.items[item].checked, list.ordered) {
        (Some(_), _) => None,
        (None, true) => {
            // Read from the right, its dot is on the left of it.
            let from_right = reading::from_right() && list_read_from(list) != Some(LayoutDirection::LeftToRight);
            let side = if from_right { "\u{200f}" } else { "" };
            Some((format!("{side}{}. ", list.start as usize + item), Some(quiet())))
        }
        (None, false) if list.has_tasks() => None,
        (None, false) => Some(("• ".to_owned(), numbered.then_some(quiet()))),
    }
}

/// A picture as large as it is, at most as wide as the text and 70 % of the window high, its corners rounded
/// (`IMG`). While it is read, nothing, as a browser draws an image not loaded yet; or, for one from the session's
/// folder, a pulsing box (`h-24 w-40`), so that what is under it moves less once it comes.
pub fn draw_picture(id: String, src: &str, picture: Picture, pictures: Pictures, layer: Option<&Slots>) -> AnyElement {
    let ask = picture.unread.then(|| {
        let (read, src) = (pictures.read.clone(), src.to_owned());
        canvas(move |_, _, cx| cx.defer(move |cx| read(&src, cx)), |_, _, _, _| {})
            .absolute()
            .size_0()
    });
    let shown = match picture.image {
        Some(image) => {
            let natural = image.size(0);
            let (width, height) = (natural.width.0 as f32, natural.height.0 as f32);
            let widest = widest(&image, pictures.window_height);
            let src = src.to_owned();
            div()
                .debug_selector(move || format!("reply-image:{src}"))
                .w_full()
                .max_w(px(widest))
                .aspect_ratio(width / height)
                .child(img(image).size_full().rounded(px(RADIUS_MD)))
                .into_any_element()
        }
        None if picture.folder => place(
            anim::pulse(SharedString::from(format!("{id}-pulse")), 1., || {
                div()
                    .w(px(160.))
                    .h(px(96.))
                    .rounded(px(RADIUS_MD))
                    .bg(alpha(FOREGROUND(), 0x0d))
            }),
            layer,
        ),
        None => div().into_any_element(),
    };
    let src = src.to_owned();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || format!("reply-picture:{src}"))
        .relative()
        .w_full()
        .flex()
        .child(shown)
        .children(ask)
        .into_any_element()
}

impl Md<'_> {
    /// `numbered`: the block is in an ordered list. `path`: the blocks it is in.
    fn block(&self, key: &str, block: &Block, place: Place, numbered: bool, path: &Path) -> Flowed {
        match block {
            Block::Paragraph(spans) => {
                let margin = place.paragraph_margin();
                if matches!(place, Place::Flow)
                    && let Some(draw) = self.paragraph
                    && let Some(drawn) = draw(&Paragraph { key, spans, path }, self)
                {
                    return Flowed {
                        goes_itself: true,
                        ..Flowed::new(drawn, margin, margin)
                    };
                }
                let path = match place.paragraph(self.look) {
                    Some(kind) => path.inside(key.to_owned(), kind),
                    None => path.clone(),
                };
                Flowed::new(self.text(key, spans, &path), margin, margin)
            }
            Block::Heading { level, spans } => {
                let look = heading(*level);
                let heading = div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .text_size(px(look.size * self.scale))
                    .line_height(relative(look.leading))
                    .font_weight(look.weight)
                    .when(look.muted, |h| h.text_color(quiet()))
                    .child(self.text(key, spans, &path.inside(key.to_owned(), Kind::Block)));
                Flowed::new(heading, look.top, look.bottom)
            }
            Block::CodeBlock { lang, code, open } => {
                let fence = Fence {
                    key,
                    lang,
                    code,
                    open: *open,
                    path,
                };
                let drawn = (self.fence.and_then(|draw| draw(&fence, self)))
                    .unwrap_or_else(|| self.code_block(key, lang, code, path).into_any_element());
                Flowed::new(drawn, 16., 16.)
            }
            Block::List(list) => self.list(key, list, place, numbered, path),
            Block::Quote(blocks) => {
                let path = path.inside(key.to_owned(), Kind::Block);
                let (quote, top, bottom) = stack(
                    blocks
                        .iter()
                        .enumerate()
                        .map(|(i, block)| self.block(&format!("{key}-{i}"), block, Place::Flow, numbered, &path)),
                );
                let quote = quote.border_l_2().border_color(line()).pl(px(12.)).text_color(quiet());
                Flowed::new(quote, top.max(8.), bottom.max(8.))
            }
            Block::Table(table) => Flowed::new(self.table(key, table, path), 12., 12.),
            Block::Rule => Flowed::new(div().h(px(1.)).bg(line()), 16., 16.),
            Block::Html(text) => Flowed::new(div().min_w_0().child(text.to_string()), 0., 0.),
        }
    }

    /// `inlines` drawn as `id`, its links controls the keys come to: ringed in a card as gasho-web's `Link` is, elsewhere
    /// as Chromium rings an `<a>` (`components/markdown.tsx`'s have no ring of their own).
    fn rich(&self, id: SharedString, inlines: Inlines) -> RichText {
        let stops = self.link_stops(&id, &inlines, None);
        let peeks = (self.peeks.as_ref()).filter(|_| inlines.links.iter().any(|link| link.peek.is_some()));
        let rich = rich_text(id, Rc::new(inlines))
            .keys(stops, self.look == Look::Text)
            .follow(self.follow());
        match peeks {
            Some(peeks) => rich.peeks(peeks.clone()),
            None => rich,
        }
    }

    fn follow(&self) -> Option<Follow> {
        self.plugin.as_ref().map(|plugin| plugin.follow.clone())
    }

    /// `inlines` drawn as `id`, a piece of the text in `path`.
    fn rich_piece(&self, id: SharedString, inlines: Inlines, path: &Path) -> AnyElement {
        let mark = Mark::new(id.clone(), inlines.text.clone(), path.clone(), Copied::of(&inlines));
        self.piece(self.rich(id, inlines), mark)
    }

    /// `element`, a piece of the text, `mark`.
    pub fn piece(&self, element: impl Laid, mark: Mark) -> AnyElement {
        self.picks.piece(element, mark).into_any_element()
    }

    /// The focus of each of the links of `inlines`, drawn as `id`, in what `across` scrolls sideways.
    fn link_stops(&self, id: &str, inlines: &Inlines, across: Option<&ScrollHandle>) -> Vec<Stop> {
        (0..inlines.links.len())
            .map(|n| {
                let id = format!("{id}-link-{n}");
                match self.on_viewer.zip(across) {
                    Some((within, across)) => self.stops.stop_across(id, within, across, self.cx),
                    None => self.stop(id),
                }
            })
            .collect()
    }

    /// The control `id` of the text.
    pub fn stop(&self, id: String) -> Stop {
        match self.on_viewer {
            Some(within) => self.stops.stop_in(id, within, self.cx),
            None => self.stops.stop(id, self.cx),
        }
    }

    /// The text of a paragraph or a heading. With [`Pictures`], the images that are pictures are cut out of it, each on a
    /// line of its own, or beside the pictures right before it: gasho-web's are in the line of text (`inline-block`).
    pub fn text(&self, key: &str, spans: &[Inline], path: &Path) -> AnyElement {
        let id = |i: usize| {
            SharedString::from(if i == 0 {
                format!("{key}-text")
            } else {
                format!("{key}-text-{i}")
            })
        };
        let Some(pictures) = self.pictures else {
            return self.rich_piece(id(0), inlines_in(spans, self.look), path);
        };
        let mut cuts = cut_at_pictures(spans, self.look);
        if let [Cut::Text(_)] = cuts.as_slice()
            && let Some(Cut::Text(text)) = cuts.pop()
        {
            return self.rich_piece(id(0), text, path);
        }
        let mut column = div().min_w_0().flex().flex_col();
        let mut row: Option<Div> = None;
        for (i, cut) in cuts.into_iter().enumerate() {
            match cut {
                Cut::Text(text) => {
                    column = column.children(row.take()).child(self.rich_piece(id(i), text, path));
                }
                Cut::Break => column = column.children(row.take()),
                Cut::Picture(src, picture) => {
                    let id = format!("{key}-picture-{i}");
                    let picture = draw_picture(id, &src, picture, pictures, self.layer);
                    // Side by side, with a space's room between them, as far as the line goes.
                    let line = row
                        .take()
                        .unwrap_or_else(|| div().flex().flex_wrap().items_center().gap(px(4.)));
                    row = Some(line.child(picture));
                }
            }
        }
        column.children(row).into_any_element()
    }

    /// `CodeBlock`: its language and a copy button over it, its lines never wrapped. In the copied text, a `figure`
    /// with a `figcaption` of its language and its button, each a flex item, over its `pre`, all blocks.
    pub fn code_block(&self, key: &str, lang: &str, code: &str, path: &Path) -> impl IntoElement + use<> {
        let figure = path.inside(key.to_owned(), Kind::Block);
        let caption = figure.inside(format!("{key}-caption"), Kind::Block);
        let scale = self.scale;
        let copied = self.copied == Some(key);
        let label = if copied {
            texts::text("conversation-copied")
        } else {
            texts::text("conversation-copy")
        };
        let copy = {
            let (copy, key, code) = (self.copy_code.clone(), key.to_owned(), code.to_owned());
            move |_: &mut Window, cx: &mut App| copy(&key, &code, cx)
        };
        let group = SharedString::from(format!("{key}-copy"));
        let color = if copied { rgb(EMERALD_TEXT) } else { MUTED_ON_GRAY() };
        let (copy_stop, code_stop) = (self.stop(format!("copy-{key}")), self.stop(format!("{key}-code")));
        let button = copy_stop
            .presses(div().id(SharedString::from(format!("copy-{key}"))), BUTTON_KEYS, copy)
            .debug_selector(|| "code-copy".into())
            .hover_group(group.clone())
            .flex_none()
            .h(px(28.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(RADIUS_MD))
            .whitespace_nowrap()
            .text_size(px(11.5 * scale))
            .text_color(rgb(color))
            .when(!copied, |b| b.hover_now(|b| b.text_color(FOREGROUND())))
            .child(
                icon(if copied { "code-check" } else { "code-copy" }, 12., rgb(color))
                    .group_hover_now(group, move |i| if copied { i } else { i.text_color(FOREGROUND()) }),
            )
            .child(
                self.piece(
                    StyledText::new(label.clone()),
                    Mark::new(
                        format!("{key}-copy-label"),
                        label,
                        caption.inside(format!("{key}-copy"), Kind::IconButton),
                        Copied::Drawn,
                    )
                    .in_button(),
                ),
            )
            // `focus-visible:ring-2 focus-visible:ring-ring`.
            .focus_ring(Some(&copy_stop.focus))
            .ring_color(RING());
        div()
            .relative()
            .min_w_0()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_XL))
            .bg(alpha(FOREGROUND(), 0x08))
            // `ring-1`: a line around it, outside it, which takes no room.
            .child(
                div()
                    .absolute()
                    .top(px(-1.))
                    .left(px(-1.))
                    .right(px(-1.))
                    .bottom(px(-1.))
                    .rounded(px(RADIUS_XL + 1.))
                    .border_1()
                    .border_color(line()),
            )
            .child(
                div()
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(14.))
                    .pr(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(MONO)
                            .text_size(px(11. * scale))
                            .text_color(MUTED_ON_GRAY())
                            .child(self.piece(
                                mono_text(lang.to_owned()),
                                Mark::new(
                                    format!("{key}-lang"),
                                    lang.to_owned().into(),
                                    caption.inside(format!("{key}-lang"), Kind::Block),
                                    Copied::Drawn,
                                ),
                            )),
                    )
                    .child(button),
            )
            // `<pre tabIndex={0}>`: the keys come to it, ringed inside it (`ring-inset ring-ring`), where the block's
            // round corners cut it (`overflow-hidden rounded-xl`).
            .child(reading::left_to_right(
                code_stop
                    .drawn(div().id(SharedString::from(format!("{key}-code"))))
                    .track_focus(&code_stop.focus)
                    .debug_selector(|| "code-scroll".into())
                    .rounded_b(px(RADIUS_XL))
                    .flex()
                    .scroll_across()
                    .map(sideways_only)
                    .child(
                        div()
                            .flex_none()
                            .min_w_full()
                            .px(px(14.))
                            .pt(px(2.))
                            .pb(px(14.))
                            .whitespace_nowrap()
                            .font_family(MONO)
                            .text_size(px(12.5 * scale))
                            .line_height(relative(1.7))
                            .text_color(alpha(FOREGROUND(), 0xe6))
                            .children(self.code_lines(
                                key,
                                lang,
                                code,
                                &figure.inside(format!("{key}-pre"), Kind::Block),
                            )),
                    )
                    .scrollbars()
                    .handle(code_stop.scroll())
                    .when_some(self.picks.row_bars(), |bars, rows| bars.in_row(&rows))
                    .focus_ring(Some(&code_stop.focus))
                    .ring_color(RING())
                    .inset(),
            ))
    }

    /// The lines of `code`, in one piece; with some of them set off ([`OfPlugin::tones`]), each of those in a piece of its
    /// own, as wide as the whole.
    fn code_lines(&self, key: &str, lang: &str, code: &str, path: &Path) -> Vec<AnyElement> {
        let piece = |n: usize, code: &str, path: Path| {
            let name = if n == 0 {
                format!("{key}-code-text")
            } else {
                format!("{key}-code-text-{n}")
            };
            let drawn = SharedString::from(expand_tabs(code));
            let mark = Mark::new(name, drawn.clone(), path, Copied::code(code));
            self.piece((self.code)(lang, drawn), mark)
        };
        let Some(plugin) = self.plugin.as_ref().filter(|plugin| !plugin.tones.is_empty()) else {
            return vec![piece(0, code, path.clone())];
        };
        let lines: Vec<&str> = code.split('\n').collect();
        let tone_of = |line: usize| (plugin.tones.iter()).find(|(at, ..)| *at == line);
        let mut pieces = Vec::new();
        let mut at = 0;
        while at < lines.len() {
            let tone = tone_of(at);
            let end = match tone {
                Some(_) => at + 1,
                None => (at..lines.len())
                    .find(|&line| tone_of(line).is_some())
                    .unwrap_or(lines.len()),
            };
            let shown = piece(
                at,
                &lines[at..end].join("\n"),
                path.inside(format!("{key}-line-{at}"), Kind::Block),
            );
            pieces.push(match tone {
                Some((_, color, ground)) => div()
                    .mx(px(-14.))
                    .px(px(14.))
                    .text_color(*color)
                    .bg(*ground)
                    .debug_selector(move || format!("code-line-{at}"))
                    .child(shown)
                    .into_any_element(),
                None => shown,
            });
            at = end;
        }
        pieces
    }

    fn list(&self, key: &str, list: &List, place: Place, numbered: bool, path: &Path) -> Flowed {
        let numbered_in = numbered || list.ordered;
        let path = path.inside(key.to_owned(), Kind::Block);
        let count = list.items.len();
        let items = list.items.iter().enumerate().map(|(i, item)| {
            let task = item.checked.is_some();
            let inside = Place::Item {
                task,
                loose: list.loose,
            };
            let item_path = path.inside(format!("{key}-{i}"), if task { Kind::TaskItem } else { Kind::Block });
            let (content, top, bottom) = stack(item.blocks.iter().enumerate().map(|(j, block)| {
                let key = format!("{key}-{i}-{j}");
                self.block(&key, block, inside, numbered_in, &item_path)
            }));
            // An item's marker sits left of it (`list-style-position: outside`); a task's box starts its first line.
            let marker = marker(list, i, numbered);
            let row = div()
                .relative()
                .min_w_0()
                .flex()
                .when_some(item.checked, |row, checked| {
                    let task = self.plugin.as_ref().and_then(|plugin| plugin.task.clone());
                    match (task, item.mark) {
                        (Some(check), Some(mark)) => {
                            let id = format!("{key}-{i}-task");
                            let stop = self.stops.stop(id.clone(), self.cx);
                            let control = div()
                                .id(SharedString::from(id))
                                .debug_selector(move || format!("task-{mark}"))
                                .rounded(px(2.))
                                .cursor_pointer()
                                .child(task_mark(checked, true));
                            let control = stop
                                .presses(control, BUTTON_KEYS, move |_, cx| check(mark, !checked, cx))
                                .focus_ring(Some(&stop.focus))
                                .ring_color(RING());
                            row.child(task_box(control, self.scale))
                        }
                        _ => row.child(task_box(task_mark(checked, false), self.scale)),
                    }
                })
                .child(content.flex_1())
                .when_some(marker, |row, (marker, color)| {
                    row.child(
                        div()
                            .absolute()
                            .top_0()
                            .right(relative(1.))
                            .whitespace_nowrap()
                            .when_some(color, |marker, color| marker.text_color(rgb(color)))
                            .child(marker),
                    )
                });
            // `space-y-1`: 4px under each item but the last.
            Flowed::new(row, top, if i + 1 < count { bottom.max(4.) } else { bottom })
        });
        let (column, top, bottom) = stack(items);
        let margin = place.list_margin(self.look);
        let indent = if list.has_tasks() && !list.ordered { 4. } else { 20. };
        Flowed::new(column.pl(px(indent)), top.max(margin), bottom.max(margin))
    }

    fn table(&self, key: &str, table: &Table, path: &Path) -> impl IntoElement + use<> {
        // A book's is scrolled sideways to the link the keys come to, and stays there while it is not drawn.
        let across = (self.of_book).then(|| self.stop(format!("{key}-table")).scroll().clone());
        let cells = |row: &[Vec<Inline>], r: usize| {
            (row.iter().enumerate())
                .map(|(c, cell)| {
                    let inlines = inlines_in(cell, self.look);
                    let id = format!("{key}-{r}-{c}");
                    TableCell {
                        stops: self.link_stops(&id, &inlines, across.as_ref()),
                        inlines: Rc::new(inlines),
                    }
                })
                .collect()
        };
        let table = div()
            .id(SharedString::from(format!("{key}-table")))
            .min_w_0()
            .flex()
            .scroll_across()
            .map(sideways_only)
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(line())
            .text_size(px(13. * self.scale))
            .child(TableFit {
                key: SharedString::from(key.to_owned()),
                look: if self.of_book {
                    TableLook::Book
                } else {
                    TableLook::Markdown
                },
                aligns: table.aligns.clone(),
                head: cells(&table.head, 0),
                rows: (table.rows.iter().enumerate())
                    .map(|(r, row)| cells(row, r + 1))
                    .collect(),
                outline: self.look == Look::Text,
                follow: self.follow(),
                picks: self.picks.clone(),
                path: path.inside(key.to_owned(), Kind::Block),
            })
            .scrollbars()
            .when_some(across.as_ref(), |bars, across| bars.handle(across));
        match self.picks.kept_scroll(key) {
            Some(scroll) => (table.handle(&scroll)).when_some(self.picks.row_bars(), |bars, rows| bars.in_row(&rows)),
            None => table,
        }
    }
}

/// The room on each side of a figure's table's cell (`px-3`).
const FIGURE_CELL_X: f32 = 12.;

/// The data of a figure's table.
pub struct FigureTable<'a> {
    pub head: &'a [String],
    pub rows: &'a [Vec<String>],
    /// The columns of numbers, aligned to the right.
    pub numeric: &'a [bool],
    /// A line under the table.
    pub note: Option<&'a str>,
}

/// A figure's table, as gasho-web's `TableView` draws it: in a rounded frame, 12.5px, its columns of numbers aligned
/// to the right; the line under it (`note`) in 11.5px. Its text is picked from in `path`.
pub fn figure_table(key: &str, table: &FigureTable, picks: &TextPicks, path: &Path) -> Div {
    let path = path.inside(key.to_owned(), Kind::Block);
    let cells = |row: &[String]| {
        row.iter()
            .map(|cell| TableCell {
                inlines: Rc::new(Inlines {
                    text: SharedString::from(cell.clone()),
                    ..Inlines::default()
                }),
                stops: Vec::new(),
            })
            .collect()
    };
    let aligns = (table.numeric.iter())
        .map(|&numeric| Some(if numeric { TextAlign::Right } else { TextAlign::Left }))
        .collect();
    div()
        .debug_selector(|| "figure-table".to_owned())
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(line())
        .child(
            div()
                .id(SharedString::from(format!("{key}-table")))
                .min_w_0()
                .flex()
                .scroll_across()
                .map(sideways_only)
                .text_size(px(12.5))
                .child(TableFit {
                    key: SharedString::from(key.to_owned()),
                    look: TableLook::Figure,
                    aligns,
                    head: cells(table.head),
                    rows: table.rows.iter().map(|row| cells(row)).collect(),
                    outline: false,
                    follow: None,
                    picks: picks.clone(),
                    path: path.clone(),
                })
                .scrollbars(),
        )
        .when_some(table.note, |frame, note| {
            let note = SharedString::from(note.to_owned());
            frame.child(
                div()
                    .border_t_1()
                    .border_color(line())
                    .px(px(FIGURE_CELL_X))
                    .py(px(6.))
                    .text_size(px(11.5))
                    .text_color(MUTED_FG())
                    .child({
                        let key = SharedString::from(format!("{key}-note"));
                        let mark = Mark::new(
                            key.clone(),
                            note.clone(),
                            path.inside(key, Kind::Paragraph),
                            Copied::Drawn,
                        );
                        picks.piece(StyledText::new(note), mark)
                    }),
            )
        })
}

/// A box that scrolls sideways (`overflow-x-auto`) only for a sideways scroll: the wheel scrolls what it is in. It
/// takes the trackpad's swipes ([`takes_swipes`]).
pub fn sideways_only(mut scroll: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
    scroll.style().restrict_scroll_to_axis = Some(true);
    takes_swipes(scroll)
}

/// Where the pointer was over a box that scrolls sideways as the trackpad last scrolled it.
#[derive(Default)]
struct SwipeTaken(Option<Point<Pixels>>);

impl Global for SwipeTaken {}

/// A box that scrolls sideways takes the trackpad's swipes over it: the pages do not flip under it
/// ([`swipe_taken`]). It hears the scroll before what it is in does.
pub fn takes_swipes(scroll: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
    scroll.on_scroll(|event, _, cx| take_swipe(event, cx))
}

/// Takes `event`, which scrolled a box sideways, from the pages ([`takes_swipes`]).
pub fn take_swipe(event: &ScrollEvent, cx: &mut App) {
    cx.set_global(SwipeTaken(Some(event.position)));
}

/// Whether a box that scrolls sideways took `event` ([`takes_swipes`]), which is heard after it.
pub fn swipe_taken(event: &ScrollEvent, cx: &mut App) -> bool {
    let taken = cx.try_global::<SwipeTaken>().and_then(|taken| taken.0) == Some(event.position);
    if taken {
        cx.set_global(SwipeTaken(None));
    }
    taken
}

/// The colors of Chromium's disabled checkbox in the dark (`color-scheme: dark`): its edge, and its ground when checked;
/// its ground when not; its check.
const TASK_BOX_EDGE: Shade = Shade::new(0x9b9b9b, 0x8f8f8f);
const TASK_BOX_GROUND: Shade = Shade::new(0xaaaaaa, 0xffffff);
const TASK_BOX_CHECK: Shade = Shade::new(0xd7d7d7, 0xffffff);

/// The width of a space in Gen Interface JP, to its size: what follows a task's box before its text.
const SPACE_EM: f32 = 0.28125;

/// A task's box, in the middle of its item's first line, 6px and a space before its text.
fn task_box(mark: impl IntoElement, scale: f32) -> impl IntoElement {
    div()
        .flex_none()
        .h(px(14. * scale * LEADING))
        .mr(px(6. + 14. * scale * SPACE_EM))
        .flex()
        .items_center()
        .child(mark)
}

/// The mark of a task: as Chromium draws a disabled checkbox in the dark (13px); one that can be checked (`pressed`) as
/// the app's own boxes are.
fn task_mark(checked: bool, pressed: bool) -> impl IntoElement {
    let (edge, ground, check) = match (pressed, checked) {
        (false, true) => (rgb(TASK_BOX_EDGE), rgb(TASK_BOX_EDGE), rgb(TASK_BOX_CHECK)),
        (false, false) => (rgb(TASK_BOX_EDGE), rgb(TASK_BOX_GROUND), rgb(TASK_BOX_CHECK)),
        (true, true) => (PRIMARY(), PRIMARY(), PRIMARY_FG()),
        (true, false) => (border_hover(), BACKGROUND(), PRIMARY_FG()),
    };
    div()
        .size(px(13.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(2.))
        .border_1()
        .border_color(edge)
        .bg(ground)
        .when(checked, |b| b.child(icon("task-check", 13., check)))
}

/// A table laid out as the browser lays out one 100% wide (`table-layout: auto`): each column between the widest
/// word of its cells and their widest line, the room beyond the widest lines shared by those widths, the room short of
/// them taken from the columns by how much they can shrink. Its cells are measured as it is laid out.
struct TableFit {
    key: SharedString,
    look: TableLook,
    aligns: Vec<Option<TextAlign>>,
    head: Vec<TableCell>,
    rows: Vec<Vec<TableCell>>,
    /// Its links are ringed as Chromium rings an `<a>` ([`RichText::keys`]).
    outline: bool,
    /// Takes the links that do something else than open their URL.
    follow: Option<Follow>,
    /// Where its cells say they are drawn, and where it is (a `table`, whose rows are `tr`s and cells `th`s and `td`s).
    picks: TextPicks,
    path: Path,
}

/// How a table's cells look.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TableLook {
    /// A Markdown table's (`markdown.tsx`).
    Markdown,
    /// A book's: as a Markdown table's, but its heads wrap, as a browser's do, and are not drawn where they are all empty,
    /// as those of a table without a heading are; and its cells may have lines of their own.
    Book,
    /// A figure's (`TableView`): the head on `bg-surface` in the muted color, the cells `px-3`, a column aligned to
    /// the right one of numbers, unwrapped and in tabular figures, no line under the last row (`last:border-0`).
    Figure,
}

impl TableLook {
    fn cell_x(self) -> f32 {
        match self {
            Self::Markdown | Self::Book => CELL_X,
            Self::Figure => FIGURE_CELL_X,
        }
    }
}

/// A cell of a table: its text, and the focus of each of its links.
struct TableCell {
    inlines: Rc<Inlines>,
    stops: Vec<Stop>,
}

/// A column's narrowest and widest, with its cells' room.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fit {
    min: f32,
    max: f32,
}

/// Bounded two-generation cache of intrinsic table column widths, keyed by all inputs that affect cell measurement.
const MAX_TABLE_FITS: usize = 128;
/// Skip caching tables whose total cell count is huge so streaming growth cannot retain excessive key memory.
const MAX_CACHED_TABLE_CELLS: usize = 512;

#[derive(Default)]
struct TableFitsCache {
    current: HashMap<TableFitKey, Vec<Fit>>,
    previous: HashMap<TableFitKey, Vec<Fit>>,
}

impl Global for TableFitsCache {}

impl TableFitsCache {
    fn get(&mut self, key: &TableFitKey) -> Option<Vec<Fit>> {
        if let Some(fits) = self.current.get(key) {
            return Some(fits.clone());
        }
        if let Some(fits) = self.previous.remove(key) {
            self.insert(key.clone(), fits.clone());
            return Some(fits);
        }
        None
    }

    fn insert(&mut self, key: TableFitKey, fits: Vec<Fit>) {
        if self.current.len() >= MAX_TABLE_FITS {
            self.previous = std::mem::take(&mut self.current);
        }
        self.current.insert(key, fits);
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct TableFitKey {
    font: Font,
    font_size_bits: u32,
    sans: &'static str,
    look: TableLook,
    numeric: Vec<bool>,
    from_right: bool,
    head: Vec<TableCellKey>,
    rows: Vec<Vec<TableCellKey>>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct TablePieceKey {
    start: usize,
    end: usize,
    mono: bool,
    font_weight: Option<u32>,
    font_style: Option<u8>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct TableCellKey {
    text: SharedString,
    pieces: Vec<TablePieceKey>,
}

fn cell_key(cell: &TableCell) -> TableCellKey {
    let pieces = cell
        .inlines
        .pieces
        .iter()
        .map(|piece| {
            let font_weight = piece.style.font_weight.map(|w| w.0.to_bits());
            let font_style = piece.style.font_style.map(|s| match s {
                FontStyle::Normal => 0,
                FontStyle::Italic => 1,
                FontStyle::Oblique => 2,
            });
            TablePieceKey {
                start: piece.range.start,
                end: piece.range.end,
                mono: piece.mono,
                font_weight,
                font_style,
            }
        })
        .collect();
    TableCellKey {
        text: cell.inlines.text.clone(),
        pieces,
    }
}

impl TableFit {
    fn cell_count(&self) -> usize {
        self.head.len() + self.rows.iter().map(Vec::len).sum::<usize>()
    }

    fn fit_key(&self, window: &Window) -> TableFitKey {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        TableFitKey {
            font: style.font(),
            font_size_bits: f32::from(font_size).to_bits(),
            sans: fonts::sans(),
            look: self.look,
            numeric: (0..self.aligns.len()).map(|c| self.numeric(c)).collect(),
            from_right: reading::from_right(),
            head: self.head.iter().map(cell_key).collect(),
            rows: self.rows.iter().map(|row| row.iter().map(cell_key).collect()).collect(),
        }
    }

    fn cached_fits(&self, window: &mut Window, cx: &mut App) -> Vec<Fit> {
        if self.cell_count() > MAX_CACHED_TABLE_CELLS {
            return self.fits(window);
        }
        let key = self.fit_key(window);
        if let Some(fits) = cx.default_global::<TableFitsCache>().get(&key) {
            return fits;
        }
        let fits = self.fits(window);
        cx.default_global::<TableFitsCache>().insert(key, fits.clone());
        fits
    }

    fn fits(&self, window: &mut Window) -> Vec<Fit> {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let mut head_style = style.clone();
        head_style.font_weight = FontWeight::MEDIUM;
        let mut fits = vec![Fit::default(); self.aligns.len()];
        let room = 2. * self.look.cell_x() + if self.look == TableLook::Book { CELL_SPARE } else { 0. };
        let rows = std::iter::once((&self.head, true)).chain(self.rows.iter().map(|row| (row, false)));
        for (row, head) in rows {
            for ((fit, cell), c) in fits.iter_mut().zip(row).zip(0..) {
                let runs = runs_of(&cell.inlines, if head { &head_style } else { &style }, None);
                let line = window
                    .text_system()
                    .layout_line(&cell.inlines.text, font_size, &runs, None);
                let (min, max) = if self.look == TableLook::Book {
                    widths(&cell.inlines.text, &line)
                } else {
                    let max = f32::from(line.width);
                    // `whitespace-nowrap` for the heads, and for a figure's numbers.
                    let min = if head || self.numeric(c) {
                        max
                    } else {
                        // Where the words go both ways, a word's end is no place after its start: each is laid out alone.
                        let apart = reading::from_right() && reading::has_right_to_left(&cell.inlines.text);
                        let system = window.text_system();
                        words(&cell.inlines.text)
                            .into_iter()
                            .map(|word| {
                                if apart {
                                    let runs = [style.to_run(word.len())];
                                    let word = &cell.inlines.text[word];
                                    f32::from(system.layout_line(word, font_size, &runs, None).width)
                                } else {
                                    f32::from(line.x_for_index(word.end) - line.x_for_index(word.start))
                                }
                            })
                            .fold(0., f32::max)
                    };
                    (min, max)
                };
                fit.min = fit.min.max(min + room);
                fit.max = fit.max.max(max + room);
            }
        }
        fits
    }

    /// Whether the column `c` is a figure's of numbers.
    fn numeric(&self, c: usize) -> bool {
        self.look == TableLook::Figure && self.aligns.get(c) == Some(&Some(TextAlign::Right))
    }

    /// The text of the cell `c` of the row `r`.
    fn cell(&self, cell: &TableCell, r: usize, c: usize) -> AnyElement {
        let key = SharedString::from(format!("{}-{r}-{c}", self.key));
        let text = rich_text(key.clone(), cell.inlines.clone())
            .keys(cell.stops.clone(), self.outline)
            .follow(self.follow.clone());
        let path = (self.path)
            .inside(format!("{}-r{r}", self.key), Kind::Block)
            .inside(key.clone(), Kind::Cell);
        let mark = Mark::new(key, cell.inlines.text.clone(), path, Copied::of(&cell.inlines));
        self.picks.piece(text, mark).into_any_element()
    }

    fn build(&self, fits: &[Fit]) -> AnyElement {
        let narrowest: f32 = fits.iter().map(|fit| fit.min).sum();
        let figure = self.look == TableLook::Figure;
        let is_headless = self.look == TableLook::Book && self.head.iter().all(|cell| cell.inlines.text.is_empty());
        // Cells whose factors are less than 1 together give up only as much of the room that there is not.
        let shrink = if self.look == TableLook::Book { 1000. } else { 1. };
        let row = |cells: &[TableCell], head: bool, r: usize| {
            let last = !head && r == self.rows.len();
            div()
                .flex()
                .when(head, |row| {
                    row.bg(if figure { SURFACE() } else { HIGHLIGHT() })
                        .when(figure, |row| row.text_color(MUTED_FG()))
                        .rounded_t(px(RADIUS_LG - 1.))
                        .font_weight(FontWeight::MEDIUM)
                        .when(self.look != TableLook::Book, |row| row.whitespace_nowrap())
                })
                .children(
                    cells
                        .iter()
                        .zip(fits)
                        .zip(&self.aligns)
                        .enumerate()
                        .map(|(c, ((cell, fit), align))| {
                            let mut cell_box = div()
                                .min_w(px(fit.min))
                                .flex_basis(px(fit.max))
                                .px(px(self.look.cell_x()))
                                .py(px(6.))
                                .when(!(figure && last), |b| b.border_b_1())
                                .border_color(if head { line() } else { alpha(line(), 0x99) })
                                .when(!head && self.numeric(c), |b| b.whitespace_nowrap().tabular_nums())
                                .when_some(*align, |b, align| b.text_align(align))
                                .child(self.cell(cell, r, c));
                            cell_box.style().flex_grow = Some(fit.max);
                            cell_box.style().flex_shrink = Some(shrink * (fit.max - fit.min) / fit.max);
                            cell_box
                        }),
                )
        };
        div()
            .flex_1()
            .min_w(px(narrowest))
            .flex()
            .flex_col()
            .children((!is_headless).then(|| row(&self.head, true, 0)))
            .children(self.rows.iter().enumerate().map(|(r, cells)| row(cells, false, r + 1)))
            .into_any_element()
    }
}

impl Element for TableFit {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let fits = self.cached_fits(window, cx);
        let mut table = self.build(&fits);
        (table.request_layout(window, cx), table)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: gpui::Bounds<Pixels>,
        table: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        table.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: gpui::Bounds<Pixels>,
        table: &mut AnyElement,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        table.paint(window, cx);
    }
}

/// How wide `text`, laid out as `line`, is at its narrowest, broken wherever gpui may break it, and at its widest, broken
/// only where it is itself. The spaces after a word count, which gpui wants room for on the word's line.
fn widths(text: &str, line: &LineLayout) -> (f32, f32) {
    let breaks: Vec<usize> = LineSegmenter::new_for_non_complex_scripts(Default::default())
        .segment_str(text)
        .collect();
    let ends: Vec<usize> = text.match_indices('\n').map(|(end, _)| end).collect();
    let (mut stretches, mut lines) = (vec![0_f32; breaks.len() + 1], vec![0_f32; ends.len() + 1]);
    let mut glyphs = line.runs.iter().flat_map(|run| run.glyphs.iter()).peekable();
    while let Some(glyph) = glyphs.next() {
        let at = glyph.index;
        if text.as_bytes().get(at) == Some(&b'\n') {
            continue;
        }
        let next = glyphs.peek().map_or(line.width, |next| next.position.x);
        let wide = f32::from(next - glyph.position.x);
        stretches[breaks.partition_point(|start| *start <= at)] += wide;
        lines[ends.partition_point(|end| *end < at)] += wide;
    }
    let widest = |widths: Vec<f32>| widths.into_iter().fold(0., f32::max);
    (widest(stretches), widest(lines))
}

/// The stretches of `text` no line may break inside: between spaces, a CJK character each, a hyphen ending one.
fn words(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        let end = i + c.len_utf8();
        if c.is_whitespace() {
            words.push(start..i);
        } else if is_cjk(c) {
            words.extend([start..i, i..end]);
        } else if c == '-' {
            words.push(start..end);
        } else {
            continue;
        }
        start = end;
    }
    words.push(start..text.len());
    words
}

/// Tabs as `pre` shows them: to the next column of four (`tab-size: 4`).
pub fn expand_tabs(code: &str) -> String {
    if !code.contains('\t') {
        return code.to_owned();
    }
    let mut out = String::with_capacity(code.len() + 16);
    let mut column = 0;
    for c in code.chars() {
        match c {
            '\t' => {
                let spaces = 4 - column % 4;
                out.extend(std::iter::repeat_n(' ', spaces));
                column += spaces;
            }
            '\n' => {
                out.push(c);
                column = 0;
            }
            _ => {
                out.push(c);
                column += 1;
            }
        }
    }
    out
}

/// The text of `spans` as it looks where it is drawn, its images links to them.
pub fn inlines_in(spans: &[Inline], look: Look) -> Inlines {
    let mut built = Built {
        look,
        ..Built::default()
    };
    built.from_right = has_code(spans) && has_from_right(spans);
    built.add(spans, HighlightStyle::default());
    built.take()
}

/// Whether `spans` contain any inline code span (the only construct that consults `from_right`).
fn has_code(spans: &[Inline]) -> bool {
    spans.iter().any(|span| match span {
        Inline::Code(_) => true,
        Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => has_code(spans),
        Inline::Link { label, .. } => has_code(label),
        Inline::Text(_) | Inline::Image { .. } | Inline::Break => false,
    })
}

/// Whether `spans` have a letter read from the right.
fn has_from_right(spans: &[Inline]) -> bool {
    spans.iter().any(|span| match span {
        Inline::Text(text) | Inline::Code(text) | Inline::Image { alt: text, .. } => reading::has_right_to_left(text),
        Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => has_from_right(spans),
        Inline::Link { label, .. } => has_from_right(label),
        Inline::Break => false,
    })
}

/// A part of a text, as [`cut_at_pictures`] cuts it.
#[derive(Debug)]
pub enum Cut {
    Text(Inlines),
    /// An image drawn as a picture, with its address as written.
    Picture(String, Picture),
    /// A line break right after a picture: what follows starts a line of its own.
    Break,
}

/// `spans` cut where an image is a picture: the texts around them, without the line breaks before a picture nor the
/// spaces between two pictures.
pub fn cut_at_pictures(spans: &[Inline], look: Look) -> Vec<Cut> {
    let mut built = Built {
        look,
        cutting: true,
        ..Built::default()
    };
    built.from_right = has_code(spans) && has_from_right(spans);
    built.add(spans, HighlightStyle::default());
    built.cut();
    built.cuts
}

#[derive(Default)]
struct Built {
    text: String,
    pieces: Vec<Piece>,
    grounds: Vec<Range<usize>>,
    links: Vec<Link>,
    dotted: Vec<Range<usize>>,
    /// An image that is a picture is cut out of the text, rather than its link.
    cutting: bool,
    cuts: Vec<Cut>,
    /// The text ends with a line break, and nothing after it: a picture next takes a line of its own without it.
    broken: bool,
    look: Look,
    titles: Vec<Title>,
    /// It has letters read from the right: its code is marked off from them.
    from_right: bool,
}

impl Built {
    fn take(&mut self) -> Inlines {
        Inlines {
            text: std::mem::take(&mut self.text).into(),
            pieces: std::mem::take(&mut self.pieces),
            grounds: std::mem::take(&mut self.grounds),
            links: std::mem::take(&mut self.links),
            dotted: std::mem::take(&mut self.dotted),
            muted_decoration: self.look == Look::Card,
            titles: std::mem::take(&mut self.titles),
        }
    }

    /// Ends the text before a picture, or at the end.
    fn cut(&mut self) {
        if std::mem::take(&mut self.broken) {
            self.text.pop();
        }
        if self.text.trim().is_empty() {
            self.take();
        } else {
            let text = self.take();
            self.cuts.push(Cut::Text(text));
        }
    }

    fn push(&mut self, text: &str, style: HighlightStyle, mono: bool) {
        let start = self.text.len();
        self.text.push_str(text);
        self.broken &= text.is_empty();
        if !text.is_empty() && (mono || style != HighlightStyle::default()) {
            self.pieces.push(Piece {
                range: start..self.text.len(),
                style,
                mono,
            });
        }
    }

    fn add(&mut self, spans: &[Inline], style: HighlightStyle) {
        for span in spans {
            let start = self.text.len();
            match span {
                Inline::Text(text) => self.push(text, style, false),
                Inline::Break if self.text.is_empty() && matches!(self.cuts.last(), Some(Cut::Picture(..))) => {
                    self.cuts.push(Cut::Break);
                }
                Inline::Break => {
                    self.text.push('\n');
                    self.broken = true;
                }
                Inline::Code(code) => {
                    let (open, close) = code_rooms(self.from_right);
                    self.push(open, style, false);
                    let code_style = HighlightStyle {
                        color: Some(FOREGROUND().into()),
                        ..style
                    };
                    self.push(code, code_style, true);
                    self.push(close, style, false);
                    self.grounds.push(start..self.text.len());
                }
                Inline::Strong(children) => self.add(
                    children,
                    HighlightStyle {
                        font_weight: Some(FontWeight::SEMIBOLD),
                        color: match self.look {
                            Look::Text => style.color,
                            Look::Card => Some(FOREGROUND().into()),
                        },
                        ..style
                    },
                ),
                Inline::Emphasis(children) => self.add(
                    children,
                    HighlightStyle {
                        font_style: Some(FontStyle::Italic),
                        ..style
                    },
                ),
                Inline::Strike(children) => self.add(
                    children,
                    HighlightStyle {
                        color: Some(quiet().into()),
                        strikethrough: Some(StrikethroughStyle {
                            thickness: px(1.),
                            color: None,
                        }),
                        ..style
                    },
                ),
                Inline::Link { label, to } => {
                    match to {
                        Some(to) => {
                            self.add(label, underlined(style, Some(self.decoration())));
                            self.link(start, to, true);
                        }
                        None => {
                            self.add(label, style);
                            self.disabled(start);
                        }
                    }
                    // The link ends where the text does, a line break in it included.
                    self.broken = false;
                }
                Inline::Image {
                    src,
                    picture: Some(picture),
                    ..
                } if self.cutting => {
                    self.cut();
                    self.cuts.push(Cut::Picture(src.to_string(), picture.clone()));
                }
                // `ImageLink`: underlined in the text's color; in a card, a link as any other (`Link`).
                Inline::Image { label, to, .. } => match to {
                    Some(to) => {
                        let card = self.look == Look::Card;
                        let decoration = card.then(|| self.decoration());
                        self.push(label, underlined(style, decoration), false);
                        self.link(start, to, card);
                    }
                    None => {
                        self.push(label, style, false);
                        if self.look == Look::Card {
                            self.disabled(start);
                        }
                    }
                },
            }
        }
    }

    /// The color links are underlined in (`decoration-neutral-500`, in a card `decoration-muted-foreground`).
    fn decoration(&self) -> gpui::Hsla {
        rgb(match self.look {
            Look::Text => SUBTLE_FG(),
            Look::Card => MUTED_FG(),
        })
        .into()
    }

    /// The `title` of the text from `start` on, in a card, whose links have one (`Link`).
    fn title(&mut self, start: usize, text: SharedString) {
        if self.look == Look::Card && self.text.len() > start {
            self.titles.push(Title {
                range: start..self.text.len(),
                text,
            });
        }
    }

    /// The text from `start` on, a link that does not open.
    fn disabled(&mut self, start: usize) {
        if self.text.len() > start {
            self.dotted.push(start..self.text.len());
            self.title(start, texts::text(DISABLED_LINK));
        }
    }

    /// The text from `start` on, a link `to` somewhere.
    fn link(&mut self, start: usize, to: &LinkTo, hover_underline: bool) {
        if let Some(title) = &to.title {
            self.title(start, title.clone());
        }
        if self.text.len() > start {
            self.links.push(Link {
                range: start..self.text.len(),
                href: to.href.clone(),
                hover_underline,
                peek: to.peek.clone(),
            });
        }
    }
}

fn underlined(style: HighlightStyle, color: Option<gpui::Hsla>) -> HighlightStyle {
    HighlightStyle {
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color,
            wavy: false,
        }),
        ..style
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margins_that_meet_collapse_to_the_larger_and_the_outer_ones_go_through() {
        // h2 (20, 8), p (8, 8), code (16, 16), hr (16, 16)
        assert_eq!(
            collapse([(20., 8.), (8., 8.), (16., 16.), (16., 16.)]),
            (vec![8., 16., 16.], 20., 16.)
        );
        assert_eq!(collapse([]), (vec![], 0., 0.));
    }

    #[test]
    fn headings_have_gasho_web_s_sizes_line_heights_margins_and_weights() {
        let h = |size, leading, top, bottom, weight, muted| Heading {
            size,
            leading,
            top,
            bottom,
            weight,
            muted,
        };
        assert_eq!(heading(1), h(18., 28. / 18., 20., 8., FontWeight::SEMIBOLD, false));
        assert_eq!(heading(2), h(16., 24. / 16., 20., 8., FontWeight::SEMIBOLD, false));
        assert_eq!(heading(3), h(14., 20. / 14., 16., 6., FontWeight::SEMIBOLD, false));
        assert_eq!(heading(4), h(14., 20. / 14., 12., 4., FontWeight::SEMIBOLD, false));
        assert_eq!(heading(5), h(14., 20. / 14., 12., 4., FontWeight::MEDIUM, false));
        assert_eq!(heading(6), h(14., 20. / 14., 12., 4., FontWeight::MEDIUM, true));
    }

    #[test]
    fn paragraphs_and_lists_in_an_item_have_the_item_s_margins() {
        assert_eq!(Place::Flow.paragraph_margin(), 8.);
        let item = |task, loose| Place::Item { task, loose };
        assert_eq!(item(false, true).paragraph_margin(), 4.);
        assert_eq!(item(false, false).paragraph_margin(), 0.);
        assert_eq!(item(true, true).paragraph_margin(), 0.);
        assert_eq!(Place::Flow.list_margin(Look::Text), 8.);
        assert_eq!(item(false, false).list_margin(Look::Text), 4.);
        assert_eq!(item(true, false).list_margin(Look::Text), 8.);
        // A card's items give their lists `my-1`, a task's too.
        assert_eq!(Place::Flow.list_margin(Look::Card), 8.);
        assert_eq!(item(false, false).list_margin(Look::Card), 4.);
        assert_eq!(item(true, false).list_margin(Look::Card), 4.);
    }

    #[test]
    fn numbers_count_on_from_the_first_in_the_muted_color_and_bullets_are_the_text_s_but_in_an_ordered_list() {
        let item = |checked| ListItem {
            checked,
            mark: None,
            blocks: vec![],
        };
        let list = |ordered, start, items| List {
            ordered,
            start,
            loose: false,
            items,
        };
        let numbered = list(true, 3, vec![item(None), item(Some(true)), item(None)]);
        assert_eq!(marker(&numbered, 0, false), Some(("3. ".into(), Some(MUTED_FG()))));
        assert_eq!(marker(&numbered, 1, false), None);
        assert_eq!(marker(&numbered, 2, false), Some(("5. ".into(), Some(MUTED_FG()))));
        let bullets = list(false, 1, vec![item(None)]);
        assert_eq!(marker(&bullets, 0, false), Some(("• ".into(), None)));
        // In an ordered list: its `marker:text-muted-foreground` is on its descendants' markers too.
        assert_eq!(marker(&bullets, 0, true), Some(("• ".into(), Some(MUTED_FG()))));
        assert_eq!(
            marker(&list(false, 1, vec![item(Some(false)), item(None)]), 1, false),
            None
        );
    }

    #[test]
    fn the_number_of_an_item_goes_as_its_list_is_read() {
        reading::read_from_right(true);
        let numbers = |text: &str| {
            let list = List {
                ordered: true,
                start: 1,
                loose: false,
                items: vec![ListItem {
                    checked: None,
                    mark: None,
                    blocks: vec![Block::Paragraph(vec![Inline::Text(text)])],
                }],
            };
            marker(&list, 0, false).unwrap().0
        };
        assert_eq!(numbers("افتح الملف"), "\u{200f}1. ");
        assert_eq!(numbers("Open the file"), "1. ");
    }

    #[test]
    fn a_table_cell_breaks_between_words_after_hyphens_and_around_cjk() {
        let text = "ab cd-ef 日本x";
        let words: Vec<&str> = words(text).into_iter().map(|w| &text[w]).collect();
        assert_eq!(words, ["ab", "cd-", "ef", "", "日", "", "本", "x"]);
    }

    #[test]
    fn code_shows_tabs_to_the_next_column_of_four() {
        assert_eq!(expand_tabs("\tx\n ab\ty"), "    x\n ab y");
    }

    #[test]
    fn a_copy_button_says_it_copied_for_1_8_seconds() {
        assert_eq!(COPIED_FOR, Duration::from_millis(1800));
    }

    #[test]
    fn inline_code_keeps_bidi_isolation_only_when_rtl_text_is_present() {
        let (ltr_open, ltr_close) = code_rooms(false);
        let (rtl_open, rtl_close) = code_rooms(true);

        let ltr = inlines_in(
            &[Inline::Text("Run "), Inline::Code("cargo fmt"), Inline::Text(" now")],
            Look::Text,
        );
        assert_eq!(ltr.text.as_ref(), format!("Run {ltr_open}cargo fmt{ltr_close} now"));

        let rtl = inlines_in(
            &[Inline::Text("افتح "), Inline::Code("README.md"), Inline::Text(" الآن")],
            Look::Text,
        );
        assert_eq!(rtl.text.as_ref(), format!("افتح {rtl_open}README.md{rtl_close} الآن"));

        // Nested code inside Strong still triggers RTL isolation when sibling text is RTL.
        let nested = inlines_in(
            &[Inline::Text("שלום "), Inline::Strong(vec![Inline::Code("git status")])],
            Look::Text,
        );
        assert_eq!(nested.text.as_ref(), format!("שלום {rtl_open}git status{rtl_close}"));
    }

    #[test]
    fn table_fits_cache_distinguishes_keys_and_bounds_entries() {
        let key_with = |font_size: f32, from_right: bool, cell: &str| TableFitKey {
            font: gpui::font("Gen Interface JP"),
            font_size_bits: font_size.to_bits(),
            sans: "Gen Interface JP",
            look: TableLook::Markdown,
            numeric: vec![false],
            from_right,
            head: vec![TableCellKey {
                text: SharedString::from("H"),
                pieces: vec![],
            }],
            rows: vec![vec![TableCellKey {
                text: SharedString::from(cell.to_owned()),
                pieces: vec![],
            }]],
        };
        let mut cache = TableFitsCache::default();
        let k1 = key_with(13., false, "alpha");
        let k2 = key_with(15., false, "alpha");
        let k3 = key_with(13., true, "alpha");
        let fits = vec![Fit { min: 40., max: 80. }];
        cache.insert(k1.clone(), fits.clone());
        assert_eq!(cache.get(&k1), Some(fits.clone()));
        assert_eq!(cache.get(&k2), None, "font size change must miss");
        assert_eq!(cache.get(&k3), None, "RTL direction change must miss");

        // Exceeding MAX_TABLE_FITS rotates current -> previous and keeps recent entries hot.
        for i in 0..(MAX_TABLE_FITS + 10) {
            cache.insert(key_with(13., false, &format!("row-{i}")), fits.clone());
        }
        assert!(cache.current.len() <= MAX_TABLE_FITS);
        assert!(cache.previous.len() <= MAX_TABLE_FITS);
        assert_eq!(
            cache.get(&key_with(13., false, "row-0")),
            Some(fits.clone()),
            "previous generation hit promotes into current"
        );
    }
}
