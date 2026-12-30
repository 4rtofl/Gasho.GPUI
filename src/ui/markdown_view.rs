// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Markdown drawn as gasho-web's `MarkdownText` and `UserMarkdown` draw it (`components/markdown.tsx`), with its code
//! blocks as `CodeBlock` (`components/ui/ai-response.tsx`): the blocks one under another with CSS's margins between
//! them, the larger of two that meet. In a card of a reply, as the card's own
//! `MarkdownBlocks` draws them ([`Look::Card`]).

use crate::ui::theme::{EMERALD_TEXT, HIGHLIGHT, Shade, alpha, rgb};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::github_refs::{self, Paragraph, Reading};
use gasho_gpui::i18n;
use gasho_gpui::markdown::{self, Alignment, Block, Inline, List, Table};
use gasho_gpui::media_controller::{Media, Outcome};
use gasho_gpui::reply_image::{ReplyImage, reply_image};
use gasho_gpui::reply_visual;
use gpui::{
    AnyElement, App, Context, Div, Element, ElementId, FontStyle, FontWeight, Global, GlobalElementId, HighlightStyle,
    InspectorElementId, LayoutDirection, LayoutId, Pixels, Point, RenderImage, Rgba, ScrollEvent, ScrollHandle,
    SharedString, StrikethroughStyle, StyledText, TextAlign, UnderlineStyle, Window, canvas, div, img, prelude::*, px,
    relative,
};

use super::anim::{self, GroupHoverExt, HoverColorsExt, Slots};
use super::conversation_pick::{Copied, Kind, Laid, Mark, Path, TextPicks};
use super::detail::{VisualTurn, place};
use super::focus_ring::FocusRingExt;
use super::fonts::{MonoText, is_cjk, mono_text};
use super::icons::icon;
use super::reading;
use super::reply_visuals;
use super::rich_text::{Follow, Inlines, Link, Piece, RichText, Title, code_rooms, rich_text, runs_of};
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{BUTTON_KEYS, Stop, Stops};
use super::theme::*;
use super::touch::ScrollsAcross as _;
use super::{Detail, Root, trial};

/// How long a copy button says it copied (`useCopy`).
pub(super) const COPIED_FOR: Duration = Duration::from_millis(1800);

/// The body's line height (`leading-relaxed`), which its blocks keep unless they set their own.
const LEADING: f32 = 1.625;

/// The room on each side of a table's cell (`px-2.5`).
const CELL_X: f32 = 10.;

/// How Markdown looks where it is drawn: as gasho-web's `MarkdownText` draws it, or in a card of a reply, as the card's
/// `MarkdownBlocks` does (`components/ui/ai-response.tsx`), which a card's parser reads ([`gasho_gpui::markdown::card`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Look {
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
pub(super) type CopyCode = Rc<dyn Fn(&str, &str, &mut App)>;

/// Where a text's Markdown is drawn.
pub(super) struct Md<'a> {
    pub(super) scale: f32,
    pub(super) look: Look,
    /// The focus of its controls.
    pub(super) stops: &'a Stops,
    /// The key of the code block copied last, while its button says so.
    pub(super) copied: Option<&'a str>,
    pub(super) copy_code: CopyCode,
    /// The text (the second) of a code block said to be in a language (the first), as it is drawn.
    pub(super) code: &'a dyn Fn(&str, SharedString) -> MonoText,
    /// An agent's reply in the conversation, with what it has besides.
    pub(super) reply: Option<Reply<'a>>,
    /// Its images are pictures.
    pub(super) pictures: Option<Pictures<'a>>,
    /// Where its moving parts move, as [`place`] takes it: the box that stands for a picture being read pulses, a
    /// figure being made turns and pulses.
    pub(super) layer: Option<&'a Slots>,
    /// Its text is picked out with the mouse: where its pieces of text say they are drawn.
    pub(super) picks: &'a TextPicks,
    /// What scrolls it in the Viewer, over the conversation: Tab brings its links and its code into view there.
    pub(super) on_viewer: Option<&'a ScrollHandle>,
    /// What a plugin's text has of its own.
    pub(super) plugin: Option<OfPlugin<'a>>,
    pub(super) cx: &'a App,
}

/// What a text of a plugin's view does on its own (the trial feature wasm-plugins, Gasho Canary's alone).
#[cfg_attr(not(feature = "canary"), allow(dead_code))]
pub(super) struct OfPlugin<'a> {
    /// Takes the links that do something else than open their URL.
    pub(super) follow: Follow,
    /// Checks a task or not, by where its box is in the text ([`ListItem::mark`](gasho_gpui::markdown::ListItem::mark)):
    /// none while they are not pressed.
    pub(super) task: Option<CheckTask>,
    /// The lines of its code set off, by their place in it, each with its color and its ground.
    pub(super) tones: &'a [(usize, Rgba, Rgba)],
}

/// Checks the task whose box is there, or not.
pub(super) type CheckTask = Rc<dyn Fn(usize, bool, &mut App)>;

/// What only an agent's reply has: its `gasho-ui` blocks are figures, and its numbers of issues links.
pub(super) struct Reply<'a> {
    pub(super) detail: &'a Detail,
    /// Its `data-table` is a figure too (the trial feature `reply-data-table`).
    pub(super) data_table: bool,
    /// Its numbers of issues and pull requests are links with their cards (the trial feature `github-ref-cards`, on a
    /// working server that reads GitHub).
    pub(super) github_refs: bool,
    pub(super) visual_turn: VisualTurn,
    /// The window is at least 640px wide (Tailwind's `sm:`): a figure's tile has `sm:p-5`.
    pub(super) wide: bool,
    pub(super) cx: &'a Context<'a, Root>,
}

/// Reads the image at a URL.
pub(super) type ReadPicture = Rc<dyn Fn(&str, &mut App)>;

/// Where the images of a text are drawn as pictures (gasho-web's `ReplyImage`).
#[derive(Clone, Copy)]
pub(super) struct Pictures<'a> {
    /// What the image at a URL shows as a picture: none where it is its link.
    pub(super) find: &'a dyn Fn(&str) -> Option<Picture>,
    /// Reads the image at a URL.
    pub(super) read: &'a ReadPicture,
    /// A picture is at most 70 % of it high (`max-h-[70vh]`).
    pub(super) window_height: Pixels,
}

/// What an image of a text shows as a picture, for now.
pub(super) struct Picture {
    /// Once read.
    pub(super) image: Option<Arc<RenderImage>>,
    /// It is read from the session's folder, as the files panel reads it: a pulsing box stands for it meanwhile.
    pub(super) folder: bool,
    /// It was not asked for yet: it is, once drawn, as gasho-web reads it once on the page.
    pub(super) unread: bool,
}

/// How wide `image` is drawn at most: as wide as it is, and no higher than 70% of the window.
pub(super) fn widest(image: &RenderImage, window_height: Pixels) -> f32 {
    let natural = image.size(0);
    let (width, height) = (natural.width.0 as f32, natural.height.0 as f32);
    width.min(width * f32::from(window_height) * 0.7 / height)
}

/// What the image at `src` of a reply shows as a picture ([`Pictures::find`]): none where it is neither on the web nor an
/// image on the working server, one on the working server while it is not connected (`online`), or one that could not be
/// read or shown.
pub(super) fn reply_picture(detail: &Detail, src: &str, online: bool) -> Option<Picture> {
    let at = reply_image(src, detail.cwd.as_deref())?;
    let folder = matches!(at, ReplyImage::Local { rel: Some(_), .. });
    if matches!(at, ReplyImage::Local { .. }) && !online {
        return None;
    }
    let (image, unread) = match detail.media.get(at.key()) {
        None => (None, true),
        Some(Media::Reading(_)) => (None, false),
        Some(Media::Done(Outcome::Loaded(image))) => (Some(image.clone()), false),
        Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))) => return None,
    };
    Some(Picture { image, folder, unread })
}

/// The blocks of a text (`BODY`): 14px, the first one's top margin and the last one's bottom margin left out.
pub(super) fn body(key: &str, blocks: &[Block], md: &Md) -> AnyElement {
    let path = Path::new(key.to_owned(), Kind::Block);
    stack(blocks.iter().enumerate().map(|(i, block)| {
        let flowed = md.block(&format!("{key}-{i}"), block, Place::Flow, false, &path);
        Flowed {
            element: match read_from(block) {
                Some(LayoutDirection::LeftToRight) if !flowed.goes_itself => reading::left_to_right(flowed.element),
                _ => flowed.element,
            },
            ..flowed
        }
    }))
    .0
    .text_size(px(14. * md.scale))
    .line_height(relative(LEADING))
    .into_any_element()
}

/// The side that `block` is read from, by its first letter, as a browser's `dir="auto"`: an English reply starts at the
/// left on screens read from right to left too. None for what has no letters, and for a block of code, whose code alone
/// is from left to right, as is what a figure draws ([`reply_visuals::figure`]).
fn read_from(block: &Block) -> Option<LayoutDirection> {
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
pub(super) fn spans_read_from(inlines: &[Inline]) -> Option<LayoutDirection> {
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
    /// What is in it goes each the way it is read, whatever the letters of the block are: a reply's cards, in place of
    /// their tickets.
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
pub(super) fn quiet() -> gpui::Rgba {
    MUTED_ON_GRAY()
}

/// The lines of Markdown: a quote's, a rule, a table's and those around code. Light's `--border` is opaque, and lost on
/// the ground of what the person sent: black at 10% is the same on white, and shows there too.
pub(super) fn line() -> gpui::Rgba {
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
            let from_right = i18n::reads_right_to_left() && list_read_from(list) != Some(LayoutDirection::LeftToRight);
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
pub(super) fn draw_picture(
    id: String,
    src: &str,
    picture: Picture,
    pictures: Pictures,
    layer: Option<&Slots>,
) -> AnyElement {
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
                if let Some(reply) = &self.reply
                    && matches!(place, Place::Flow)
                    && let Some(cards) = trial::reply_cards(self, reply, key, spans, path)
                {
                    return Flowed {
                        goes_itself: true,
                        ..Flowed::new(cards, margin, margin)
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
                if let Some(reply) = self.reply.as_ref().filter(|_| lang == reply_visual::LANG) {
                    // gasho-web's `FenceView` and `ReplyVisual` (`my-4`).
                    let read = reply.detail.transcript_cache.visual(code, reply.data_table);
                    let drawn = match (&read.visual, &read.check.spec) {
                        (Some(visual), Some(spec)) => reply_visuals::figure(key, visual, spec, self, reply, path),
                        _ if reply.visual_turn == VisualTurn::Streaming && *open != Some(false) => {
                            reply_visuals::being_made(key, read.named, self.layer)
                        }
                        _ => reply_visuals::not_drawn(key, &read, code, self, reply, path),
                    };
                    return Flowed::new(drawn, 16., 16.);
                }
                Flowed::new(self.code_block(key, lang, code, path), 16., 16.)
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
            Block::Html(text) => Flowed::new(div().min_w_0().child(text.clone()), 0., 0.),
        }
    }

    /// `inlines` drawn as `id`, its links controls the keys come to: ringed in a card as gasho-web's `Link` is, elsewhere
    /// as Chromium rings an `<a>` (`components/markdown.tsx`'s have no ring of their own).
    fn rich(&self, id: SharedString, inlines: Inlines) -> RichText {
        let stops = self.link_stops(&id, &inlines);
        let peeks = (self.reply.as_ref()).filter(|_| inlines.links.iter().any(|link| link.peek.is_some()));
        let rich = rich_text(id, Rc::new(inlines))
            .keys(stops, self.look == Look::Text)
            .follow(self.follow());
        match peeks {
            Some(reply) => rich.peeks(reply.peeks()),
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
    pub(super) fn piece(&self, element: impl Laid, mark: Mark) -> AnyElement {
        self.picks.piece(element, mark).into_any_element()
    }

    /// The focus of each of the links of `inlines`, drawn as `id`.
    fn link_stops(&self, id: &str, inlines: &Inlines) -> Vec<Stop> {
        (0..inlines.links.len())
            .map(|n| self.stop(format!("{id}-link-{n}")))
            .collect()
    }

    /// The control `id` of the text.
    fn stop(&self, id: String) -> Stop {
        match self.on_viewer {
            Some(within) => self.stops.stop_in(id, within, self.cx),
            None => self.stops.stop(id, self.cx),
        }
    }

    /// The text of a paragraph or a heading. With [`Pictures`], the images that are pictures are cut out of it, each on a
    /// line of its own, or beside the pictures right before it: gasho-web's are in the line of text (`inline-block`).
    pub(super) fn text(&self, key: &str, spans: &[Inline], path: &Path) -> AnyElement {
        let id = |i: usize| {
            SharedString::from(if i == 0 {
                format!("{key}-text")
            } else {
                format!("{key}-text-{i}")
            })
        };
        let Some(pictures) = self.pictures else {
            return self.rich_piece(id(0), self.text_inlines(spans), path);
        };
        let mut cuts = cut_at_pictures(spans, self.look, self.reading(), &|url| (pictures.find)(url).is_some());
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
                Cut::Picture(url) => {
                    let picture = (pictures.find)(&url)
                        .map(|p| draw_picture(format!("{key}-picture-{i}"), &url, p, pictures, self.layer));
                    // Side by side, with a space's room between them, as far as the line goes.
                    let line = row
                        .take()
                        .unwrap_or_else(|| div().flex().flex_wrap().items_center().gap(px(4.)));
                    row = Some(line.children(picture));
                }
            }
        }
        column.children(row).into_any_element()
    }

    /// How the numbers of issues and pull requests are read in it: only in a reply, with the trial feature.
    fn reading(&self) -> Option<&Reading> {
        (self.reply.as_ref())
            .filter(|reply| reply.github_refs)
            .map(|reply| &reply.detail.reading)
    }

    /// The text of `spans` as it is drawn here, without its pictures.
    pub(super) fn text_inlines(&self, spans: &[Inline]) -> Inlines {
        inlines_with(spans, self.look, self.reading())
    }

    /// `CodeBlock`: its language and a copy button over it, its lines never wrapped. In the copied text, a `figure`
    /// with a `figcaption` of its language and its button, each a flex item, over its `pre`, all blocks.
    pub(super) fn code_block(&self, key: &str, lang: &str, code: &str, path: &Path) -> impl IntoElement + use<> {
        let figure = path.inside(key.to_owned(), Kind::Block);
        let caption = figure.inside(format!("{key}-caption"), Kind::Block);
        let scale = self.scale;
        let copied = self.copied == Some(key);
        let label = SharedString::from(if copied {
            i18n::text("conversation-copied")
        } else {
            i18n::text("conversation-copy")
        });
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
        let cells = |row: &[Vec<Inline>], r: usize| {
            (row.iter().enumerate())
                .map(|(c, cell)| {
                    let inlines = inlines_in(cell, self.look);
                    TableCell {
                        stops: self.link_stops(&format!("{key}-{r}-{c}"), &inlines),
                        inlines: Rc::new(inlines),
                    }
                })
                .collect()
        };
        div()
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
                look: TableLook::Markdown,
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
    }
}

/// The room on each side of a figure's table's cell (`px-3`).
const FIGURE_CELL_X: f32 = 12.;

/// A figure's table, as gasho-web's `TableView` draws it: in a rounded frame, 12.5px, its columns of numbers aligned
/// to the right; the line under it (`note`) in 11.5px. Its text is picked from in `path`.
pub(super) fn figure_table(key: &str, table: &reply_visual::Table, picks: &TextPicks, path: &Path) -> Div {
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
        .map(|&numeric| Some(if numeric { Alignment::Right } else { Alignment::Left }))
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
                    head: cells(&table.head),
                    rows: table.rows.iter().map(|row| cells(row)).collect(),
                    outline: false,
                    follow: None,
                    picks: picks.clone(),
                    path: path.clone(),
                })
                .scrollbars(),
        )
        .when_some(table.note.clone(), |frame, note| {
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
                            note.clone().into(),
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
pub(super) fn sideways_only(mut scroll: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
    scroll.style().restrict_scroll_to_axis = Some(true);
    takes_swipes(scroll)
}

/// Where the pointer was over a box that scrolls sideways as the trackpad last scrolled it.
#[derive(Default)]
struct SwipeTaken(Option<Point<Pixels>>);

impl Global for SwipeTaken {}

/// A box that scrolls sideways takes the trackpad's swipes over it: the pages do not flip under it
/// ([`swipe_taken`]). It hears the scroll before what it is in does.
pub(super) fn takes_swipes(scroll: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
    scroll.on_scroll(|event, _, cx| take_swipe(event, cx))
}

/// Takes `event`, which scrolled a box sideways, from the pages ([`takes_swipes`]).
pub(super) fn take_swipe(event: &ScrollEvent, cx: &mut App) {
    cx.set_global(SwipeTaken(Some(event.position)));
}

/// Whether a box that scrolls sideways took `event` ([`takes_swipes`]), which is heard after it.
pub(super) fn swipe_taken(event: &ScrollEvent, cx: &mut App) -> bool {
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
    aligns: Vec<Option<Alignment>>,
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
#[derive(Clone, Copy, PartialEq, Eq)]
enum TableLook {
    /// A Markdown table's (`markdown.tsx`).
    Markdown,
    /// A figure's (`TableView`): the head on `bg-surface` in the muted color, the cells `px-3`, a column aligned to
    /// the right one of numbers, unwrapped and in tabular figures, no line under the last row (`last:border-0`).
    Figure,
}

impl TableLook {
    fn cell_x(self) -> f32 {
        match self {
            Self::Markdown => CELL_X,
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
#[derive(Clone, Copy, Default)]
struct Fit {
    min: f32,
    max: f32,
}

impl TableFit {
    fn fits(&self, window: &mut Window) -> Vec<Fit> {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let mut head_style = style.clone();
        head_style.font_weight = FontWeight::MEDIUM;
        let mut fits = vec![Fit::default(); self.aligns.len()];
        let cell_x = self.look.cell_x();
        let rows = std::iter::once((&self.head, true)).chain(self.rows.iter().map(|row| (row, false)));
        for (row, head) in rows {
            for ((fit, cell), c) in fits.iter_mut().zip(row).zip(0..) {
                let runs = runs_of(&cell.inlines, if head { &head_style } else { &style }, None);
                let line = window
                    .text_system()
                    .layout_line(&cell.inlines.text, font_size, &runs, None);
                let max = f32::from(line.width);
                // `whitespace-nowrap` for the heads, and for a figure's numbers.
                let min = if head || self.numeric(c) {
                    max
                } else {
                    // Where the words go both ways, a word's end is no place after its start: each is laid out alone.
                    let apart = i18n::reads_right_to_left() && reading::has_right_to_left(&cell.inlines.text);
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
                fit.min = fit.min.max(min + 2. * cell_x);
                fit.max = fit.max.max(max + 2. * cell_x);
            }
        }
        fits
    }

    /// Whether the column `c` is a figure's of numbers.
    fn numeric(&self, c: usize) -> bool {
        self.look == TableLook::Figure && self.aligns.get(c) == Some(&Some(Alignment::Right))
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
        let row = |cells: &[TableCell], head: bool, r: usize| {
            let last = !head && r == self.rows.len();
            div()
                .flex()
                .when(head, |row| {
                    row.bg(if figure { SURFACE() } else { HIGHLIGHT() })
                        .when(figure, |row| row.text_color(MUTED_FG()))
                        .rounded_t(px(RADIUS_LG - 1.))
                        .font_weight(FontWeight::MEDIUM)
                        .whitespace_nowrap()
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
                                .when_some(*align, |b, align| {
                                    b.text_align(match align {
                                        Alignment::Left => TextAlign::Left,
                                        Alignment::Center => TextAlign::Center,
                                        Alignment::Right => TextAlign::Right,
                                    })
                                })
                                .child(self.cell(cell, r, c));
                            cell_box.style().flex_grow = Some(fit.max);
                            cell_box.style().flex_shrink = Some((fit.max - fit.min) / fit.max);
                            cell_box
                        }),
                )
        };
        div()
            .flex_1()
            .min_w(px(narrowest))
            .flex()
            .flex_col()
            .child(row(&self.head, true, 0))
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
        let fits = self.fits(window);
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
pub(super) fn expand_tabs(code: &str) -> String {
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

/// The text of `spans`, and how its parts are drawn.
#[cfg(test)]
fn inlines(spans: &[Inline]) -> Inlines {
    inlines_in(spans, Look::Text)
}

/// The text of `spans` as it looks where it is drawn.
fn inlines_in(spans: &[Inline], look: Look) -> Inlines {
    inlines_with(spans, look, None)
}

/// The text of `spans` as it looks where it is drawn, its numbers of issues and pull requests read as `refs` says.
fn inlines_with(spans: &[Inline], look: Look, refs: Option<&Reading>) -> Inlines {
    let mut built = Built {
        look,
        numbers: refs.map(Paragraph::new),
        ..Built::default()
    };
    built.from_right = has_from_right(spans);
    built.add(spans, HighlightStyle::default());
    built.take()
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
pub(super) enum Cut {
    Text(Inlines),
    /// An image drawn as a picture, by its address as written.
    Picture(String),
    /// A line break right after a picture: what follows starts a line of its own.
    Break,
}

/// `spans` cut where an image is a picture, as `picture` says by its address: the texts around them, without the line
/// breaks before a picture nor the spaces between two pictures. An image in a link stays its link.
pub(super) fn cut_at_pictures(
    spans: &[Inline],
    look: Look,
    refs: Option<&Reading>,
    picture: &dyn Fn(&str) -> bool,
) -> Vec<Cut> {
    let mut built = Built {
        look,
        numbers: refs.map(Paragraph::new),
        picture: Some(picture),
        ..Built::default()
    };
    built.from_right = has_from_right(spans);
    built.add(spans, HighlightStyle::default());
    built.cut();
    built.cuts
}

#[derive(Default)]
struct Built<'p> {
    text: String,
    pieces: Vec<Piece>,
    grounds: Vec<Range<usize>>,
    links: Vec<Link>,
    dotted: Vec<Range<usize>>,
    /// Whether an image is a picture, cut out of the text, rather than its link.
    picture: Option<&'p dyn Fn(&str) -> bool>,
    cuts: Vec<Cut>,
    in_link: bool,
    /// The text ends with a line break, and nothing after it: a picture next takes a line of its own without it.
    broken: bool,
    look: Look,
    titles: Vec<Title>,
    /// The numbers of issues and pull requests are read, with the text before them, and are links with their cards.
    numbers: Option<Paragraph<'p>>,
    /// It has letters read from the right: its code is marked off from them.
    from_right: bool,
}

impl Built<'_> {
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
                Inline::Text(text) if self.in_link => {
                    self.unread(text);
                    self.push(text, style, false);
                }
                Inline::Text(text) => self.push_refs(text, style),
                Inline::Break if self.text.is_empty() && matches!(self.cuts.last(), Some(Cut::Picture(_))) => {
                    self.cuts.push(Cut::Break);
                }
                Inline::Break => {
                    self.unread("\n");
                    self.text.push('\n');
                    self.broken = true;
                }
                Inline::Code(code) => {
                    self.unread(code);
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
                Inline::Link { label, url } => {
                    let in_link = std::mem::replace(&mut self.in_link, true);
                    let peek = self.numbers.as_ref().and_then(|_| github_refs::of_url(url));
                    match markdown::safe_href(url) {
                        Some(href) if peek.is_some() => {
                            self.add(label, underlined(style, Some(self.decoration())));
                            if let (Some(numbers), Some(key)) = (&mut self.numbers, &peek) {
                                numbers.linked(key);
                            }
                            self.peek_link(start, &href, peek);
                        }
                        Some(href) => {
                            self.add(label, underlined(style, Some(self.decoration())));
                            self.link(start, &href, true);
                        }
                        None => {
                            self.add(label, style);
                            if self.text.len() > start {
                                self.dotted.push(start..self.text.len());
                                self.title(start, i18n::text(DISABLED_LINK).into());
                            }
                        }
                    }
                    self.in_link = in_link;
                    // The link ends where the text does, a line break in it included.
                    self.broken = false;
                }
                Inline::Image { url, .. } if !self.in_link && self.picture.is_some_and(|picture| picture(url)) => {
                    self.unread("\n");
                    self.cut();
                    self.cuts.push(Cut::Picture(url.clone()));
                }
                // `ImageLink`: underlined in the text's color; in a card, a link as any other (`Link`).
                Inline::Image { alt, url } => {
                    let label = markdown::image_label(alt, url);
                    self.unread(&label);
                    match markdown::safe_href(url) {
                        Some(href) => {
                            let card = self.look == Look::Card;
                            let decoration = card.then(|| self.decoration());
                            self.push(&label, underlined(style, decoration), false);
                            self.link(start, &href, card);
                        }
                        None if self.look == Look::Card => {
                            self.push(&label, style, false);
                            if self.text.len() > start {
                                self.dotted.push(start..self.text.len());
                                self.title(start, i18n::text(DISABLED_LINK).into());
                            }
                        }
                        None => self.push(&label, style, false),
                    }
                }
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

    /// `text` is not read for numbers, but it may name the repository of those after it.
    fn unread(&mut self, text: &str) {
        if let Some(numbers) = &mut self.numbers {
            numbers.skip(text);
        }
    }

    /// `text`, its numbers of issues and pull requests, where they are read, links with their cards, underlined as the
    /// other links are.
    fn push_refs(&mut self, text: &str, style: HighlightStyle) {
        let mut at = 0;
        let found = self.numbers.as_mut().map(|numbers| numbers.text(text));
        for found in found.unwrap_or_default() {
            self.push(&text[at..found.range.start], style, false);
            let start = self.text.len();
            self.push(
                &text[found.range.clone()],
                underlined(style, Some(self.decoration())),
                false,
            );
            let href = github_refs::url_of(&found.key);
            let href = if text[found.range.clone()].starts_with("https://") {
                text[found.range.clone()].to_owned()
            } else {
                href
            };
            self.peek_link(start, &href, Some(found.key));
            at = found.range.end;
        }
        self.push(&text[at..], style, false);
    }

    /// A link to an issue or a pull request: it has no `title`, as its card is where the `title` would be.
    fn peek_link(&mut self, start: usize, href: &str, peek: Option<gasho_gpui::state::GitHubRefKey>) {
        if self.text.len() > start {
            self.links.push(Link {
                range: start..self.text.len(),
                href: markdown::opens(href).then(|| href.to_owned().into()),
                hover_underline: true,
                peek,
            });
        }
    }

    fn link(&mut self, start: usize, href: &str, hover_underline: bool) {
        let host = markdown::host_of(href);
        let title = if host.is_empty() {
            href.to_owned()
        } else {
            format!("{host} — {href}")
        };
        self.title(start, title.into());
        if self.text.len() > start {
            self.links.push(Link {
                range: start..self.text.len(),
                href: markdown::opens(href).then(|| href.to_owned().into()),
                hover_underline,
                peek: None,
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
    use gasho_gpui::github_refs::Home;
    use gasho_gpui::markdown::{Html, ListItem, parse};
    use gpui::TextStyle;

    use super::*;
    use crate::ui::rich_text::{CODE_CLOSE, CODE_OPEN, CODE_ROOM};

    fn spans_of(text: &str) -> Vec<Inline> {
        match parse(text, Html::Skip).as_slice() {
            [Block::Paragraph(spans)] => spans.clone(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn margins_that_meet_collapse_to_the_larger_and_the_outer_ones_go_through() {
        // h2 (20, 8), p (8, 8), code (16, 16), hr (16, 16)
        assert_eq!(
            collapse([(20., 8.), (8., 8.), (16., 16.), (16., 16.)]),
            (vec![8., 16., 16.], 20., 16.)
        );
        assert_eq!(collapse([]), (vec![], 0., 0.));
    }

    // 4rtofl/Gasho.Epic#1310: as a browser's `dir="auto"`.
    #[test]
    fn a_block_is_read_from_the_side_its_first_letter_is_read_from() {
        let sides = |text: &str| -> Vec<_> { parse(text, Html::Skip).iter().map(read_from).collect() };
        let (left, right) = (Some(LayoutDirection::LeftToRight), Some(LayoutDirection::RightToLeft));
        assert_eq!(sides("Hello\n\nمرحبا Hello\n\n`cargo` مرحبا"), [left, right, left]);
        assert_eq!(
            sides("# שלום\n\n- 1.\n- שלום\n\n> **日本語** שלום"),
            [right, right, left]
        );
        assert_eq!(sides("| 1 | شيء |\n|--|--|\n| a | b |"), [right]);
        assert_eq!(sides("123\n\n---\n\n```\nlet a;\n```"), [None, None, None]);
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

    // Its brackets would go to its left, as those of a word of the text's language.
    #[test]
    fn inline_code_is_from_left_to_right_in_a_text_read_from_the_right() {
        let built = inlines(&spans_of("يحذف `f()` الآن"));
        assert_eq!(built.text.as_ref(), format!("يحذف {CODE_OPEN}f(){CODE_CLOSE} الآن"));
        assert_eq!(
            &built.text[built.grounds[0].clone()],
            format!("{CODE_OPEN}f(){CODE_CLOSE}")
        );
        assert_eq!(&built.text[built.pieces[0].range.clone()], "f()");
    }

    #[test]
    fn the_number_of_an_item_goes_as_its_list_is_read() {
        i18n::use_language_on_this_thread(&i18n::ARABIC);
        let numbers = |text: &str| match &parse(text, Html::Skip)[0] {
            Block::List(list) => marker(list, 0, false).unwrap().0,
            _ => panic!("a list"),
        };
        assert_eq!(numbers("1. افتح الملف"), "\u{200f}1. ");
        assert_eq!(numbers("1. Open the file"), "1. ");
    }

    #[test]
    fn inline_code_has_room_on_each_side_on_its_ground_in_the_monospaced_font() {
        let built = inlines(&spans_of("前`x`後"));
        assert_eq!(built.text.as_ref(), format!("前{CODE_ROOM}x{CODE_ROOM}後"));
        let start = "前".len();
        assert_eq!(built.grounds.len(), 1);
        assert_eq!(built.grounds[0], start..start + 2 * CODE_ROOM.len() + 1);
        let code = &built.pieces[0];
        assert_eq!(&built.text[code.range.clone()], "x");
        assert!(code.mono);
        assert_eq!(code.style.color, Some(FOREGROUND().into()));
        // 6px at 14px: a thin and a four-per-em space of Gen Interface JP.
        assert_eq!(CODE_ROOM, "\u{2009}\u{2005}");
    }

    #[test]
    fn links_open_only_what_is_safe_and_are_drawn_as_gasho_web_draws_them() {
        let built = inlines(&spans_of(
            "[安全](HTTPS://Example.com/a) [相対](/docs) [危ない](javascript:alert(1)) ![図](https://example.com/x.png)",
        ));
        let text = |range: &Range<usize>| built.text[range.clone()].to_owned();
        let links: Vec<_> = built
            .links
            .iter()
            .map(|link| {
                (
                    text(&link.range),
                    link.href.as_ref().map(|h| h.to_string()),
                    link.hover_underline,
                )
            })
            .collect();
        assert_eq!(
            links,
            [
                ("安全".into(), Some("https://example.com/a".into()), true),
                ("相対".into(), None, true),
                ("画像：図".into(), Some("https://example.com/x.png".into()), false),
            ]
        );
        assert_eq!(built.dotted.iter().map(text).collect::<Vec<_>>(), ["危ない"]);
        let underline = |s: &str| {
            built
                .pieces
                .iter()
                .find(|piece| text(&piece.range) == s)
                .and_then(|piece| piece.style.underline)
        };
        // `decoration-neutral-500`, and the image's in the text's color.
        assert_eq!(underline("安全").and_then(|u| u.color), Some(SUBTLE_FG().into()));
        assert_eq!(underline("画像：図").map(|u| u.color), Some(None));
        assert_eq!(underline("危ない"), None);
    }

    #[test]
    fn a_link_under_the_pointer_is_underlined_in_the_text_s_color() {
        let built = inlines(&spans_of("前 [a](https://a.test) [b](https://b.test)"));
        let colors = |over| {
            runs_of(&built, &TextStyle::default(), over)
                .iter()
                .filter_map(|run| run.underline.map(|u| u.color.unwrap_or(run.color)))
                .collect::<Vec<_>>()
        };
        let subtle = SUBTLE_FG().into();
        let text_color = TextStyle::default().color;
        assert_eq!(colors(None), [subtle, subtle]);
        assert_eq!(colors(Some(1)), [subtle, text_color]);
    }

    #[test]
    fn struck_text_is_muted_and_strong_text_semibold() {
        let built = inlines(&spans_of("~~旧~~ **太**"));
        assert_eq!(built.pieces[0].style.color, Some(MUTED_FG().into()));
        assert!(built.pieces[0].style.strikethrough.is_some());
        assert_eq!(built.pieces[1].style.font_weight, Some(FontWeight::SEMIBOLD));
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

    /// What `text` is cut into where each image is a picture: the texts as written, and the pictures' addresses.
    fn cut(text: &str) -> Vec<String> {
        cut_at_pictures(&spans_of(text), Look::Text, None, &|url| !url.ends_with(".md"))
            .into_iter()
            .map(|cut| match cut {
                Cut::Text(text) => text.text.to_string(),
                Cut::Picture(url) => format!("<{url}>"),
                Cut::Break => "↵".into(),
            })
            .collect()
    }

    // gasho-web's pictures are in the line of text; here each starts a line, beside the pictures right before it. A line
    // break parts them as it does there.
    // A card's `Link`: `title={host ? `${host} — ${safe}` : safe}`, and over one not opened 「安全のためリンクを無効にしました」;
    // gasho-web's other Markdown gives its links none.
    #[test]
    fn in_a_card_a_link_says_where_it_goes_and_one_not_opened_why_once_the_pointer_rests_on_it() {
        let card = |text: &str| match markdown::card::parse(text).as_slice() {
            [Block::Paragraph(spans)] => inlines_in(spans, Look::Card),
            other => panic!("{other:?}"),
        };
        let titles = |inlines: &Inlines| -> Vec<(String, String)> {
            inlines
                .titles
                .iter()
                .map(|title| (inlines.text[title.range.clone()].to_owned(), title.text.to_string()))
                .collect()
        };
        let links = card("[文書](https://www.example.com/a) と [メモ](./notes.md) と [悪い](javascript:alert(1))");
        assert_eq!(
            titles(&links),
            [
                ("文書".to_owned(), "example.com — https://www.example.com/a".to_owned()),
                ("メモ".to_owned(), "./notes.md".to_owned()),
                ("悪い".to_owned(), "安全のためリンクを無効にしました".to_owned()),
            ]
        );
        let images = card("![図](https://example.com/a.png) ![x](javascript:alert(1))");
        assert_eq!(
            titles(&images),
            [
                (
                    "画像：図".to_owned(),
                    "example.com — https://example.com/a.png".to_owned()
                ),
                ("画像：x".to_owned(), "安全のためリンクを無効にしました".to_owned()),
            ]
        );
        assert!(inlines(&spans_of("[文書](https://example.com/a)")).titles.is_empty());
    }

    /// The links of `inlines`: each as it is written, where it goes and the number it peeks at.
    fn links_of(inlines: &Inlines) -> Vec<(String, Option<String>, Option<String>)> {
        inlines
            .links
            .iter()
            .map(|link| {
                (
                    inlines.text[link.range.clone()].to_owned(),
                    link.href.as_ref().map(|href| href.to_string()),
                    link.peek
                        .as_ref()
                        .map(|key| format!("{}/{}#{}", key.owner, key.repo, key.number)),
                )
            })
            .collect()
    }

    fn peeking(written: &str, href: &str, named: &str) -> (String, Option<String>, Option<String>) {
        (written.to_owned(), Some(href.to_owned()), Some(named.to_owned()))
    }

    // 4rtofl/Gasho.Epic#1156: in a reply, the numbers are links that open GitHub and peek at their card, without a
    // `title` (the card is where it would be); in code, they stay as written; without the trial feature, as before.
    #[test]
    fn in_a_reply_the_numbers_are_links_that_peek_and_in_code_they_are_not() {
        let reading = Reading {
            home: Some(Home {
                owner: "4rtofl".into(),
                name: "Gasho.Epic".into(),
            }),
            repos: vec![],
        };
        let card = |text: &str| match markdown::card::parse(text).as_slice() {
            [Block::Paragraph(spans)] => spans.clone(),
            other => panic!("{other:?}"),
        };
        let text = "#1122 と Gasho.Web#377 と 4rtofl/Gasho.Epic#1117 と https://github.com/4rtofl/Gasho.GPUI/pull/581 \
                    と [Gasho.GPUI の PR](https://github.com/4rtofl/Gasho.GPUI/pull/596) と `#1122` と [文書](https://example.com/a)";
        let inlines = inlines_with(&card(text), Look::Card, Some(&reading));
        assert_eq!(
            links_of(&inlines),
            [
                peeking(
                    "#1122",
                    "https://github.com/4rtofl/Gasho.Epic/issues/1122",
                    "4rtofl/Gasho.Epic#1122"
                ),
                peeking(
                    "Gasho.Web#377",
                    "https://github.com/4rtofl/Gasho.Web/issues/377",
                    "4rtofl/Gasho.Web#377"
                ),
                peeking(
                    "4rtofl/Gasho.Epic#1117",
                    "https://github.com/4rtofl/Gasho.Epic/issues/1117",
                    "4rtofl/Gasho.Epic#1117"
                ),
                peeking(
                    "https://github.com/4rtofl/Gasho.GPUI/pull/581",
                    "https://github.com/4rtofl/Gasho.GPUI/pull/581",
                    "4rtofl/Gasho.GPUI#581"
                ),
                peeking(
                    "Gasho.GPUI の PR",
                    "https://github.com/4rtofl/Gasho.GPUI/pull/596",
                    "4rtofl/Gasho.GPUI#596"
                ),
                ("文書".to_owned(), Some("https://example.com/a".to_owned()), None),
            ]
        );
        // Only the link that does not peek says where it goes once the pointer rests on it.
        let titled: Vec<_> = inlines
            .titles
            .iter()
            .map(|title| inlines.text[title.range.clone()].to_owned())
            .collect();
        assert_eq!(titled, ["文書"]);
        // Underlined as the reply's other links are, in the muted color.
        let number = &inlines.pieces[0];
        assert_eq!(number.range, 0.."#1122".len());
        assert!(number.style.underline.is_some());

        // In CommonMark's reading of a reply, the same; in code, a number is no link.
        let inlines = inlines_with(&spans_of("#1122 と `#1122`"), Look::Text, Some(&reading));
        assert_eq!(links_of(&inlines).len(), 1);
        let block = parse("```\n#1122\n```", Html::Skip);
        assert!(matches!(block.as_slice(), [Block::CodeBlock { .. }]));

        // Without the trial feature, `#1122` is text and an address the link it was.
        let inlines = inlines_with(&card(text), Look::Card, None);
        assert_eq!(
            links_of(&inlines)
                .into_iter()
                .map(|(written, _, peek)| (written, peek.is_some()))
                .collect::<Vec<_>>(),
            [
                ("https://github.com/4rtofl/Gasho.GPUI/pull/581".to_owned(), false),
                ("Gasho.GPUI の PR".to_owned(), false),
                ("文書".to_owned(), false),
            ]
        );
    }

    // 4rtofl/Gasho.GPUI#905: a repository's name before a number is read also where it is bold, inline code or a link's
    // text, which are drawn as pieces of their own; the numbers in inline code stay as written.
    #[test]
    fn a_repository_s_name_in_a_piece_of_its_own_names_the_number_after_it() {
        let repo = |name: &str| Home {
            owner: "4rtofl".into(),
            name: name.into(),
        };
        let reading = Reading {
            home: Some(repo("Gasho.Epic")),
            repos: vec![repo("Gasho.Hub")],
        };
        let peeks = |text: &str| -> Vec<(String, Option<String>)> {
            links_of(&inlines_with(&spans_of(text), Look::Text, Some(&reading)))
                .into_iter()
                .map(|(written, _, peek)| (written, peek))
                .collect()
        };
        let link = |written: &str, named: &str| (written.to_owned(), Some(named.to_owned()));
        for text in [
            "**Hub** の #73",
            "`Hub` の #73",
            "*Gasho.Hub* の **#73**",
            "**Hub の PR** #73",
            "**Hub**#73",
        ] {
            assert_eq!(peeks(text), [link("#73", "4rtofl/Gasho.Hub#73")], "{text}");
        }
        assert_eq!(
            peeks("**Hub** の **#73**・**#74** と #75"),
            [
                link("#73", "4rtofl/Gasho.Hub#73"),
                link("#74", "4rtofl/Gasho.Hub#74"),
                link("#75", "4rtofl/Gasho.Epic#75"),
            ]
        );
        assert_eq!(
            peeks("[Hub](https://github.com/4rtofl/Gasho.Hub) の #73"),
            [("Hub".to_owned(), None), link("#73", "4rtofl/Gasho.Hub#73")]
        );
        assert_eq!(
            peeks("[#1](https://github.com/rust-lang/rust/issues/1)、#2"),
            [link("#1", "rust-lang/rust#1"), link("#2", "rust-lang/rust#2")]
        );
        assert_eq!(peeks("**Bug**#73"), [link("#73", "4rtofl/Gasho.Epic#73")]);
        assert!(peeks("`Hub の #73`").is_empty());
        // A line's end ends what a name is of.
        assert_eq!(peeks("Hub\n#73"), [link("#73", "4rtofl/Gasho.Epic#73")]);
    }

    #[test]
    fn a_text_is_cut_where_its_images_are_pictures_without_the_breaks_before_them() {
        assert_eq!(cut("前\n![図](a.png)\n後"), ["前", "<a.png>", "↵", "後"]);
        assert_eq!(
            cut("![a](1.png) ![b](2.png)\n![c](3.png)"),
            ["<1.png>", "<2.png>", "↵", "<3.png>"]
        );
        assert_eq!(cut("見て ![a](1.png) ここ"), ["見て ", "<1.png>", " ここ"]);
        assert_eq!(
            cut("[リンク](https://example.test)\n![a](1.png)"),
            ["リンク", "<1.png>"]
        );
        // Not a picture, or in a link: its link, as before.
        assert_eq!(cut("前 ![メモ](notes.md) 後"), ["前 画像：メモ 後"]);
        assert_eq!(cut("[![a](1.png)](https://example.test)"), ["画像：a"]);
    }

    #[test]
    fn the_text_after_a_picture_keeps_how_it_is_drawn_from_its_own_start() {
        let cuts = cut_at_pictures(&spans_of("**太![a](1.png)字**"), Look::Text, None, &|_| true);
        let [Cut::Text(before), Cut::Picture(_), Cut::Text(after)] = cuts.as_slice() else {
            panic!("{cuts:?}");
        };
        assert_eq!(before.text.as_ref(), "太");
        assert_eq!(after.text.as_ref(), "字");
        assert_eq!(after.pieces.len(), 1);
        assert_eq!(after.pieces[0].range, 0.."字".len());
        assert_eq!(after.pieces[0].style.font_weight, Some(FontWeight::SEMIBOLD));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{Modifiers, TestAppContext};

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;

    const REPLY: &str = "# 見出し\n\n段落の `code` と [リンク](https://example.com) と [危ない](javascript:x) と [相対](/docs)\n\n\
        - [x] 済んだ\n- [ ] まだ\n\n1. 一\n2. 二\n   - 入れ子\n\n> 引用\n\n| 名前 | 説明 |\n|:--|--:|\n| `a` | 長い説明の文 |\n\n\
        ---\n\n```rust\nfn main() {\n\tprintln!(\"x\");\n}\n```\n\n脚注[^1]\n\n[^1]: 注";

    fn said(uuid: &str, role: TranscriptRole, text: &str) -> TranscriptEntry {
        TranscriptEntry {
            uuid: uuid.into(),
            ts: None,
            role,
            blocks: vec![TranscriptBlock::Text {
                text: text.into(),
                cards: Vec::new(),
            }]
            .into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        }
    }

    // 4rtofl/Gasho.Epic#1156: only an agent's reply has its numbers read, not what the user said; and only with the trial
    // feature and a gasho-daemon that reads GitHub (`Files::github_refs`).
    #[test]
    fn only_a_reply_has_its_numbers_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            if let Some(detail) = root.detail_mut() {
                detail.reading.home = Some(gasho_gpui::github_refs::Home {
                    owner: "4rtofl".into(),
                    name: "Gasho.Epic".into(),
                });
            }
            let detail = root.detail_ref().expect("the session is open");
            let spans = vec![gasho_gpui::markdown::Inline::Text("#1122 を見て".into())];
            let links = |reply: bool, github_refs: bool, look: super::Look| {
                let md = super::Md {
                    scale: 1.,
                    look,
                    stops: &detail.stops,
                    copied: None,
                    copy_code: std::rc::Rc::new(|_: &str, _: &str, _: &mut gpui::App| {}),
                    code: &|_, text| super::mono_text(text),
                    reply: reply.then_some(super::Reply {
                        detail,
                        data_table: false,
                        github_refs,
                        visual_turn: super::VisualTurn::Past,
                        wide: false,
                        cx: &*cx,
                    }),
                    pictures: None,
                    layer: None,
                    picks: &detail.text_picks,
                    on_viewer: None,
                    plugin: None,
                    cx,
                };
                md.text_inlines(&spans).links.len()
            };
            assert_eq!(links(true, true, super::Look::Card), 1, "a reply's card");
            assert_eq!(
                links(true, true, super::Look::Text),
                1,
                "a reply drawn as CommonMark reads it"
            );
            assert_eq!(links(false, true, super::Look::Text), 0, "what the user said");
            assert_eq!(links(true, false, super::Look::Card), 0, "without the trial feature");
        });
    }

    #[test]
    fn a_conversation_of_every_kind_of_block_is_drawn_and_its_code_copied_from_its_button() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            let entries = vec![
                said("u", TranscriptRole::User, "<b>太字</b> と **太字**"),
                said("a", TranscriptRole::Assistant, REPLY),
                said("s", TranscriptRole::System, "\nそのまま *出す*\n"),
            ];
            detail.transcript.apply_page("m1", "s1", entries, 0, 3, None, false);
            detail.transcript.loaded = true;
            cx.notify();
        });
        cx.run_until_parked();

        let button = cx
            .debug_bounds("code-copy")
            .expect("the code block's copy button is drawn");
        cx.simulate_mouse_move(button.center(), None, Modifiers::none());
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("fn main() {\n\tprintln!(\"x\");\n}")
        );
        let copied = root.read_with(cx, |root, _| root.detail_ref().and_then(|detail| detail.copied.clone()));
        assert!(copied.is_some(), "the button says it copied");
    }
}
